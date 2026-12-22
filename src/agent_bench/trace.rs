use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Arm, Record};

pub(super) const TOKENSAVE_TOOL_PREFIX: &str = "mcp__tokensave__";

fn is_native_retrieval(name: &str) -> bool {
    matches!(name, "Read" | "Grep" | "Glob")
}

/// Where a tool result comes from, for comparing the arms.
fn source(tool: &str) -> &'static str {
    if is_native_retrieval(tool) {
        "native_retrieval"
    } else if tool.starts_with(TOKENSAVE_TOOL_PREFIX) {
        "tokensave"
    } else {
        "other"
    }
}

/// Bytes of text and of serialized non-text blocks in a tool result's content.
fn content_bytes(content: &Value) -> Option<(u64, u64)> {
    match content {
        Value::String(text) => Some((text.len() as u64, 0)),
        Value::Array(blocks) => Some(blocks.iter().fold((0, 0), |(text, other), block| {
            match block["text"].as_str().filter(|_| block["type"] == "text") {
                Some(value) => (text + value.len() as u64, other),
                None => (text, other + block.to_string().len() as u64),
            }
        })),
        _ => None,
    }
}

/// Input tokens of one model call, whether cached or not.
fn context_tokens(usage: &Value) -> Option<u64> {
    usage["input_tokens"]
        .as_u64()?
        .checked_add(usage["cache_read_input_tokens"].as_u64()?)?
        .checked_add(usage["cache_creation_input_tokens"].as_u64()?)
}

#[derive(Default)]
struct Sizes {
    results: u64,
    content: Vec<u64>,
    text: u64,
    structured: Option<u64>,
    structured_results: u64,
}

impl Sizes {
    fn add(&mut self, event: &Value) {
        self.results += 1;
        if let (Some(text), Some(other)) =
            (event["text_bytes"].as_u64(), event["other_bytes"].as_u64())
        {
            self.content.push(text + other);
            self.text += text;
        }
        if let Some(bytes) = event["structured_bytes"].as_u64() {
            *self.structured.get_or_insert(0) += bytes;
            self.structured_results += 1;
        }
    }

    fn summary(mut self) -> Value {
        self.content.sort_unstable();
        let count = self.content.len();
        let total: u64 = self.content.iter().sum();
        // A partial sum would understate the run, so any gap leaves it unset.
        let complete = count as u64 == self.results;
        let sampled = complete && count > 0;
        json!({
            "results": self.results,
            "unmeasured_results": self.results - count as u64,
            "total_bytes": complete.then_some(total),
            // Four bytes per token is a rule of thumb, not a tokenizer count.
            "estimated_tokens_at_4_bytes": complete.then_some(total.div_ceil(4)),
            "text_bytes": complete.then_some(self.text),
            "max_bytes": self.content.last().filter(|_| sampled),
            "mean_bytes": sampled.then(|| total as f64 / count as f64),
            // Nearest rank: the smallest size covering 95% of the results.
            "p95_bytes": sampled.then(|| self.content[(count * 95).div_ceil(100) - 1]),
            "structured_copy_bytes": self.structured,
            "structured_copy_results": self.structured_results,
        })
    }
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Trace {
    pub(super) wall_ms: u128,
    pub(super) exit_ok: bool,
    pub(super) timed_out: bool,
    pub(super) cost_usd: Option<f64>,
    pub(super) tokensave_calls: u64,
    pub(super) model: Option<String>,
    /// Version that the agent itself reports, so an update during a run shows.
    #[serde(default)]
    pub(super) claude_version: Option<String>,
    pub(super) success_result: bool,
    connected: Option<bool>,
    visible_tokensave_tools: usize,
    tool_search: bool,
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_read_tokens: Option<u64>,
    cache_creation_tokens: Option<u64>,
    reported_turns: Option<u64>,
    native_calls: u64,
    native_repeats: u64,
    tool_counts: BTreeMap<String, u64>,
    events: Vec<Value>,
    #[serde(skip)]
    pub(super) answer: String,
    #[serde(skip)]
    repeats: HashMap<u64, u64>,
    #[serde(skip)]
    calls: HashMap<String, usize>,
    #[serde(skip)]
    answered: HashSet<String>,
    #[serde(skip)]
    messages: HashSet<String>,
    #[serde(skip)]
    changes: u64,
}

impl Trace {
    pub(super) fn observe(&mut self, event: Value, t_ms: u128) {
        match event["type"].as_str() {
            Some("system") if event["subtype"] == "init" => self.init(&event, t_ms),
            Some("assistant") => {
                if let Some(id) = event["message"]["id"].as_str() {
                    if self.messages.insert(id.to_owned()) {
                        let usage = &event["message"]["usage"];
                        self.events.push(json!({"event": "assistant", "t_ms": t_ms,
                            "context_tokens": context_tokens(usage)}));
                    }
                }
                if let Some(blocks) = event["message"]["content"].as_array() {
                    for block in blocks.iter().filter(|b| b["type"] == "tool_use") {
                        self.tool(block, t_ms);
                    }
                }
            }
            Some("user") => {
                if let Some(blocks) = event["message"]["content"].as_array() {
                    let results = blocks.iter().filter(|b| b["type"] == "tool_result");
                    // Claude Code attaches its own structured copy to the event.
                    // It belongs to a call only when the event has one result.
                    let structured_bytes = event
                        .get("tool_use_result")
                        .filter(|value| !value.is_null() && results.clone().count() == 1)
                        .map(|value| value.to_string().len() as u64);
                    for block in results {
                        self.tool_result(block, structured_bytes, t_ms);
                    }
                }
            }
            Some("result") => {
                self.success_result = event["subtype"] == "success" && event["is_error"] != true;
                self.cost_usd = event["total_cost_usd"]
                    .as_f64()
                    .filter(|cost| cost.is_finite() && *cost >= 0.0);
                self.input_tokens = event["usage"]["input_tokens"].as_u64();
                self.output_tokens = event["usage"]["output_tokens"].as_u64();
                self.cache_read_tokens = event["usage"]["cache_read_input_tokens"].as_u64();
                self.cache_creation_tokens = event["usage"]["cache_creation_input_tokens"].as_u64();
                self.reported_turns = event["num_turns"].as_u64();
                self.answer = event["result"].as_str().unwrap_or("").to_owned();
                self.events
                    .push(json!({"event": "result", "t_ms": t_ms, "success": self.success_result}));
            }
            _ => {}
        }
    }

    fn init(&mut self, event: &Value, t_ms: u128) {
        self.model = event["model"].as_str().map(str::to_owned);
        self.claude_version = event["claude_code_version"].as_str().map(str::to_owned);
        let tools = event["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str);
        self.visible_tokensave_tools = tools
            .clone()
            .filter(|name| name.starts_with(TOKENSAVE_TOOL_PREFIX))
            .count();
        self.tool_search = tools.into_iter().any(|name| name == "ToolSearch");
        self.connected = Some(
            event["mcp_servers"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|server| server["name"] == "tokensave" && server["status"] == "connected"),
        );
        self.events.push(json!({"event": "init", "t_ms": t_ms, "tokensave_connected": self.connected,
            "visible_tokensave_tools": self.visible_tokensave_tools, "tool_search": self.tool_search}));
    }

    fn tool(&mut self, block: &Value, t_ms: u128) {
        let (Some(name), Some(id)) = (block["name"].as_str(), block["id"].as_str()) else {
            return;
        };
        if self.calls.contains_key(id) {
            return;
        }
        let call = self.calls.len() + 1;
        self.calls.insert(id.to_owned(), call);
        let mut repeated = false;
        if is_native_retrieval(name) {
            self.native_calls += 1;
            let mut key = DefaultHasher::new();
            name.hash(&mut key);
            block["input"].to_string().hash(&mut key);
            repeated = self.repeats.insert(key.finish(), self.changes) == Some(self.changes);
            self.native_repeats += u64::from(repeated);
        }
        if name.starts_with(TOKENSAVE_TOOL_PREFIX) {
            self.tokensave_calls += 1;
        }
        if matches!(name, "Edit" | "Write" | "MultiEdit" | "Bash" | "PowerShell")
            || name.starts_with("mcp__tokensave__tokensave_str_replace")
            || name.starts_with("mcp__tokensave__tokensave_multi_str_replace")
        {
            self.changes += 1;
        }
        *self.tool_counts.entry(name.to_owned()).or_default() += 1;
        self.events.push(
            json!({"event": "tool_call", "t_ms": t_ms, "call": call, "tool": name,
            "repeated": repeated}),
        );
    }

    fn tool_result(&mut self, block: &Value, structured_bytes: Option<u64>, t_ms: u128) {
        let id = block["tool_use_id"].as_str();
        let call = id.and_then(|id| self.calls.get(id).copied());
        if id.is_some_and(|id| !self.answered.insert(id.to_owned())) {
            self.events
                .push(json!({"event": "duplicate_tool_result", "call": call, "t_ms": t_ms}));
            return;
        }
        let kind = if call.is_some() {
            "tool_result"
        } else {
            "unmatched_tool_result"
        };
        let (text_bytes, other_bytes) = content_bytes(&block["content"]).unzip();
        self.events
            .push(json!({"event": kind, "call": call, "t_ms": t_ms,
            "error": block["is_error"] == true, "text_bytes": text_bytes,
            "other_bytes": other_bytes, "structured_bytes": structured_bytes}));
    }

    /// Sizes of the tool results in the agent's event stream. `None` marks a
    /// measurement the stream or an older record does not provide.
    fn response_sizes(&self) -> Value {
        let mut names = HashMap::new();
        let mut all = Sizes::default();
        let mut by_tool: BTreeMap<&str, Sizes> = BTreeMap::new();
        let mut by_source: BTreeMap<&str, Sizes> = ["native_retrieval", "tokensave", "other"]
            .map(|name| (name, Sizes::default()))
            .into();
        let (mut matched, mut unmatched, mut duplicates) = (0_u64, 0_u64, 0_u64);
        for event in &self.events {
            match event["event"].as_str() {
                Some("tool_call") => {
                    names.insert(event["call"].as_u64(), event["tool"].as_str());
                }
                Some(kind @ ("tool_result" | "unmatched_tool_result")) => {
                    if kind == "tool_result" {
                        matched += 1;
                    } else {
                        unmatched += 1;
                    }
                    let tool = names.get(&event["call"].as_u64()).copied().flatten();
                    let tool = tool.unwrap_or("unknown");
                    all.add(event);
                    by_source.entry(source(tool)).or_default().add(event);
                    by_tool.entry(tool).or_default().add(event);
                }
                Some("duplicate_tool_result") => duplicates += 1,
                _ => {}
            }
        }
        let mut summary = all.summary();
        summary["calls_without_result"] = json!((names.len() as u64).saturating_sub(matched));
        summary["unmatched_results"] = json!(unmatched);
        summary["duplicate_results"] = json!(duplicates);
        let summaries = |groups: BTreeMap<&str, Sizes>| -> Value {
            groups
                .into_iter()
                .map(|(name, sizes)| (name.to_owned(), sizes.summary()))
                .collect::<serde_json::Map<_, _>>()
                .into()
        };
        summary["by_source"] = summaries(by_source);
        summary["by_tool"] = summaries(by_tool);
        summary
    }

    /// Context tokens of each model call. The first call holds the prompt,
    /// instructions and loaded schemas, before any tool result.
    fn context(&self) -> Value {
        let calls: Vec<Option<u64>> = self
            .events
            .iter()
            .filter(|event| event["event"] == "assistant")
            .map(|event| event["context_tokens"].as_u64())
            .collect();
        let known: Option<Vec<u64>> = calls.iter().copied().collect();
        let known = known.filter(|known| !known.is_empty());
        json!({
            "model_calls": calls.len(),
            "unmeasured_model_calls": calls.iter().filter(|tokens| tokens.is_none()).count(),
            "first_call_tokens": calls.first().copied().flatten(),
            "max_call_tokens": known.as_ref().and_then(|known| known.iter().max()),
            "mean_call_tokens": known.as_ref()
                .map(|known| known.iter().sum::<u64>() as f64 / known.len() as f64),
        })
    }

    /// Failed calls per source, and how often the agent's next call to the same
    /// tool followed a failure.
    fn failures(&self) -> Value {
        let mut names = HashMap::new();
        let mut errors: BTreeMap<&str, u64> = ["native_retrieval", "tokensave", "other"]
            .map(|name| (name, 0))
            .into();
        let mut failed = HashSet::new();
        let mut retries = 0_u64;
        for event in &self.events {
            match event["event"].as_str() {
                Some("tool_call") => {
                    let tool = event["tool"].as_str().unwrap_or("unknown");
                    names.insert(event["call"].as_u64(), tool);
                    retries += u64::from(failed.remove(tool));
                }
                Some("tool_result") if event["error"] == true => {
                    let call = event["call"].as_u64();
                    let tool = names.get(&call).copied().unwrap_or("unknown");
                    *errors.entry(source(tool)).or_default() += 1;
                    failed.insert(tool);
                }
                _ => {}
            }
        }
        json!({"errors_by_source": errors, "retries_after_error": retries})
    }

    pub(super) fn finished(&self) -> bool {
        self.exit_ok && !self.timed_out && self.success_result
    }

    pub(super) fn treatment_matches(&self, arm: Arm) -> Option<bool> {
        if arm == Arm::Baseline && self.tokensave_calls > 0 {
            return Some(false);
        }
        self.connected.map(|connected| match arm {
            Arm::Baseline => !connected && self.visible_tokensave_tools == 0,
            Arm::Tokensave | Arm::TokensaveGuided | Arm::TokensaveCandidate => {
                connected && (self.visible_tokensave_tools > 0 || self.tool_search)
            }
        })
    }

    pub(super) fn charge(&self, cap: u64) -> u64 {
        self.cost_usd
            .map_or(cap, |cost| (cost * 100.0 - 1e-10).ceil() as u64)
    }

    fn total_input_tokens(&self) -> Option<u64> {
        self.input_tokens?
            .checked_add(self.cache_read_tokens?)?
            .checked_add(self.cache_creation_tokens?)
    }

    pub(super) fn mark_native_follow_up(&mut self) {
        let mut pending_tokensave_calls = HashSet::new();
        let mut saw_tokensave_result = false;
        for event in &mut self.events {
            match event["event"].as_str() {
                Some("tool_call") => {
                    let name = event["tool"].as_str().unwrap_or_default();
                    if !saw_tokensave_result && name.starts_with(TOKENSAVE_TOOL_PREFIX) {
                        if let Some(call) = event["call"].as_u64() {
                            pending_tokensave_calls.insert(call);
                        }
                    }
                    event["native_after_tokensave"] =
                        Value::Bool(saw_tokensave_result && is_native_retrieval(name));
                }
                Some("tool_result") if !saw_tokensave_result => {
                    saw_tokensave_result = event["call"]
                        .as_u64()
                        .is_some_and(|call| pending_tokensave_calls.contains(&call));
                }
                _ => {}
            }
        }
    }

    pub(super) fn trajectory(&self) -> Value {
        let mut assistant_messages = 0;
        let mut tool_errors = 0;
        let mut native_after_tokensave = 0;
        for event in &self.events {
            match event["event"].as_str() {
                Some("assistant") => assistant_messages += 1,
                Some("tool_result") if event["error"] == true => tool_errors += 1,
                Some("tool_call") if event["native_after_tokensave"] == true => {
                    native_after_tokensave += 1;
                }
                _ => {}
            }
        }
        json!({
            "assistant_messages": assistant_messages,
            "reported_turns": self.reported_turns,
            "tokensave_calls": self.tokensave_calls,
            "native_retrieval_calls": self.native_calls,
            "native_retrieval_repeats": self.native_repeats,
            "native_after_tokensave": native_after_tokensave,
            "tool_errors": tool_errors,
            "tool_calls_by_name": self.tool_counts,
            "tool_search_calls": self.tool_counts.get("ToolSearch").copied().unwrap_or(0),
            "failures": self.failures(),
            "context": self.context(),
            "response_sizes": self.response_sizes(),
        })
    }
}

pub(super) fn delta(a: &Record, b: &Record) -> Value {
    let pass_a = a.outcome == "pass";
    let pass_b = b.outcome == "pass";
    let (a, b) = (&a.metrics, &b.metrics);
    let count =
        |a: Option<u64>, b: Option<u64>| a.zip(b).map(|(a, b)| i128::from(b) - i128::from(a));
    let (size_a, size_b) = (a.response_sizes(), b.response_sizes());
    let size = |key: &str| count(size_a[key].as_u64(), size_b[key].as_u64());
    let (context_a, context_b) = (a.context(), b.context());
    let context = |key: &str| count(context_a[key].as_u64(), context_b[key].as_u64());
    let retrieval_calls = i128::from(b.native_calls + b.tokensave_calls)
        - i128::from(a.native_calls + a.tokensave_calls);
    let total_input_tokens = count(a.total_input_tokens(), b.total_input_tokens());
    json!({
        "success": i8::from(pass_b) - i8::from(pass_a),
        "wall_ms": (pass_a && pass_b).then_some(b.wall_ms as i128 - a.wall_ms as i128),
        "cost_usd": a.cost_usd.zip(b.cost_usd).map(|(a, b)| b - a),
        "input_tokens": count(a.input_tokens, b.input_tokens),
        "total_input_tokens": total_input_tokens,
        "output_tokens": count(a.output_tokens, b.output_tokens),
        "cache_read_tokens": count(a.cache_read_tokens, b.cache_read_tokens),
        "cache_creation_tokens": count(a.cache_creation_tokens, b.cache_creation_tokens),
        "native_retrieval_calls": count(Some(a.native_calls), Some(b.native_calls)),
        "native_retrieval_repeats": count(Some(a.native_repeats), Some(b.native_repeats)),
        "retrieval_calls": retrieval_calls,
        "tokensave_calls": count(Some(a.tokensave_calls), Some(b.tokensave_calls)),
        "model_calls": context("model_calls"),
        "first_call_context_tokens": context("first_call_tokens"),
        "max_call_context_tokens": context("max_call_tokens"),
        "response_total_bytes": size("total_bytes"),
        "response_max_bytes": size("max_bytes"),
        "fewer_retrieval_calls_more_input":
            total_input_tokens.map(|tokens| retrieval_calls < 0 && tokens > 0),
        "fewer_retrieval_calls_not_cheaper":
            a.cost_usd.zip(b.cost_usd).map(|(a, b)| retrieval_calls < 0 && b >= a),
        "reported_turns": count(a.reported_turns, b.reported_turns),
        "same_reported_model": a.model.is_some() && a.model == b.model,
    })
}

pub(super) fn summarize_deltas(deltas: &[Value]) -> BTreeMap<&'static str, Value> {
    [
        "success",
        "wall_ms",
        "cost_usd",
        "input_tokens",
        "total_input_tokens",
        "output_tokens",
        "cache_read_tokens",
        "cache_creation_tokens",
        "native_retrieval_calls",
        "native_retrieval_repeats",
        "retrieval_calls",
        "tokensave_calls",
        "model_calls",
        "first_call_context_tokens",
        "max_call_context_tokens",
        "response_total_bytes",
        "response_max_bytes",
        "reported_turns",
    ]
    .into_iter()
    .map(|metric| {
        let mut count = 0;
        let mut sum = 0.0;
        let mut min = None::<f64>;
        let mut max = None::<f64>;
        for sample in deltas.iter().filter_map(|delta| delta[metric].as_f64()) {
            count += 1;
            sum += sample;
            min = Some(min.map_or(sample, |old| old.min(sample)));
            max = Some(max.map_or(sample, |old| old.max(sample)));
        }
        let mean = (count > 0).then(|| sum / f64::from(count));
        (
            metric,
            json!({"samples": count, "mean": mean, "min": min, "max": max}),
        )
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_treatment_can_succeed_without_adoption_and_raw_arguments_are_omitted() {
        let mut trace = Trace::default();
        trace.observe(
            json!({
                "type": "system", "subtype": "init", "tools": ["ToolSearch"],
                "mcp_servers": [{"name": "tokensave", "status": "connected"}],
            }),
            1,
        );
        assert_eq!(trace.treatment_matches(Arm::Tokensave), Some(true));
        assert_eq!(trace.tokensave_calls, 0);
        for id in ["t1", "t2"] {
            trace.observe(json!({
                "type": "assistant", "message": {"content": [{
                    "type": "tool_use", "name": "Read", "id": id, "input": {"file_path": "private"}
                }]},
            }), 2);
        }
        assert_eq!(trace.native_calls, 2);
        assert_eq!(trace.native_repeats, 1);
        trace.observe(
            json!({
                "type": "assistant", "message": {"id": "m1", "content": [
                    {"type": "tool_use", "name": "mcp__tokensave__tokensave_search", "id": "t3"},
                    {"type": "tool_use", "name": "Read", "id": "t4"},
                ]},
            }),
            3,
        );
        trace.observe(
            json!({
                "type": "user", "message": {"content": [{
                    "type": "tool_result", "tool_use_id": "t4", "is_error": true,
                    "content": "private",
                }]},
            }),
            4,
        );
        trace.observe(
            json!({
                "type": "result", "subtype": "success", "num_turns": 2,
                "usage": {"input_tokens": 10, "cache_read_input_tokens": 50,
                    "cache_creation_input_tokens": 5},
            }),
            5,
        );
        trace.mark_native_follow_up();
        let trajectory = trace.trajectory();
        assert_eq!(trajectory["assistant_messages"], 1);
        assert_eq!(trajectory["reported_turns"], 2);
        assert_eq!(trajectory["native_after_tokensave"], 0);
        assert_eq!(trajectory["tool_errors"], 1);
        assert_eq!(trace.total_input_tokens(), Some(65));
        assert!(!serde_json::to_string(&trace).unwrap().contains("private"));
    }

    #[test]
    fn counts_native_follow_up_after_a_tokensave_result_in_either_parallel_order() {
        for reverse in [false, true] {
            let mut trace = Trace::default();
            let mut parallel_calls = [
                json!({"type": "tool_use", "name": "mcp__tokensave__tokensave_search", "id": "search"}),
                json!({"type": "tool_use", "name": "Read", "id": "parallel"}),
            ];
            if reverse {
                parallel_calls.reverse();
            }
            trace.observe(
                json!({
                    "type": "assistant", "message": {"id": "m1", "content": parallel_calls},
                }),
                1,
            );
            trace.observe(
                json!({
                    "type": "user", "message": {"content": [
                        {"type": "tool_result", "tool_use_id": "parallel"},
                        {"type": "tool_result", "tool_use_id": "search", "is_error": true},
                    ]},
                }),
                2,
            );
            trace.observe(
                json!({
                    "type": "assistant", "message": {"id": "m2", "content": [
                        {"type": "tool_use", "name": "Grep", "id": "follow-up"},
                    ]},
                }),
                3,
            );

            // Recompute from the persisted events, even if an old flag was wrong.
            for event in trace
                .events
                .iter_mut()
                .filter(|event| event["tool"] == "Read")
            {
                event["native_after_tokensave"] = Value::Bool(true);
            }
            let mut stored: Trace =
                serde_json::from_value(serde_json::to_value(&trace).unwrap()).unwrap();
            stored.mark_native_follow_up();
            assert_eq!(stored.trajectory()["native_after_tokensave"], 1);
            for event in stored
                .events
                .iter()
                .filter(|event| event["event"] == "tool_call")
            {
                assert_eq!(event["native_after_tokensave"], event["tool"] == "Grep");
            }
        }
    }

    fn call(trace: &mut Trace, id: &str, name: &str) {
        trace.observe(
            json!({"type": "assistant", "message": {"content": [
                {"type": "tool_use", "name": name, "id": id, "input": {}},
            ]}}),
            1,
        );
    }

    fn result(trace: &mut Trace, id: &str, content: Value, structured: Value) {
        trace.observe(
            json!({"type": "user", "tool_use_result": structured, "message": {"content": [
                {"type": "tool_result", "tool_use_id": id, "content": content},
            ]}}),
            2,
        );
    }

    #[test]
    fn response_sizes_cover_both_arms_without_double_counting_or_content() {
        let mut trace = Trace::default();
        let search = "mcp__tokensave__tokensave_search";
        for (id, name) in [("a", "Read"), ("b", "Read"), ("c", search), ("d", "Grep")] {
            call(&mut trace, id, name);
        }
        result(&mut trace, "a", json!("secret é"), Value::Null);
        result(&mut trace, "b", json!(""), Value::Null);
        let image = json!({"type": "image", "source": "secret"});
        result(
            &mut trace,
            "c",
            json!([{"type": "text", "text": "secret"}, image]),
            json!({"secret": 1}),
        );
        result(&mut trace, "a", json!("secret again"), Value::Null);
        result(&mut trace, "missing", json!("secret"), Value::Null);
        result(&mut trace, "missing", json!("secret"), Value::Null);

        let other = image.to_string().len() as u64;
        let stored = serde_json::to_string(&trace).unwrap();
        assert!(!stored.contains("secret"));
        let sizes =
            serde_json::from_str::<Trace>(&stored).unwrap().trajectory()["response_sizes"].clone();
        assert_eq!(sizes["results"], 4);
        assert_eq!(sizes["total_bytes"], 9 + 6 + other + 6);
        assert_eq!(sizes["text_bytes"], 21);
        assert_eq!(sizes["max_bytes"], 6 + other);
        assert_eq!(sizes["p95_bytes"], 6 + other);
        assert_eq!(sizes["structured_copy_bytes"], 12);
        assert_eq!(sizes["structured_copy_results"], 1);
        assert_eq!(sizes["calls_without_result"], 1);
        assert_eq!(sizes["unmatched_results"], 1);
        assert_eq!(sizes["duplicate_results"], 2);
        assert_eq!(sizes["by_tool"]["unknown"]["total_bytes"], 6);
        assert_eq!(sizes["by_tool"]["Read"]["total_bytes"], 9);
        assert_eq!(sizes["by_tool"]["Read"]["mean_bytes"], 4.5);
        assert_eq!(
            sizes["by_tool"]["Read"]["structured_copy_bytes"],
            Value::Null
        );
        assert_eq!(sizes["by_tool"][search]["total_bytes"], 6 + other);
    }

    #[test]
    fn separates_fixed_context_sources_and_retries() {
        let search = "mcp__tokensave__tokensave_search";
        let mut trace = Trace::default();
        trace.observe(
            json!({"type": "system", "subtype": "init", "claude_code_version": "1.2.3"}),
            0,
        );
        for (message, read) in [("m1", 100), ("m1", 999), ("m2", 300)] {
            trace.observe(
                json!({"type": "assistant", "message": {"id": message, "content": [],
                    "usage": {"input_tokens": 1, "cache_read_input_tokens": read,
                        "cache_creation_input_tokens": 9}}}),
                1,
            );
        }
        for (id, name, error) in [
            ("a", search, true),
            ("b", "Read", false),
            ("c", search, true),
            ("d", "ToolSearch", false),
        ] {
            call(&mut trace, id, name);
            trace.observe(
                json!({"type": "user", "message": {"content": [{"type": "tool_result",
                    "tool_use_id": id, "is_error": error, "content": "12345"}]}}),
                2,
            );
        }
        assert_eq!(trace.claude_version.as_deref(), Some("1.2.3"));
        let trajectory = trace.trajectory();
        // Repeated chunks of one message are one model call.
        assert_eq!(trajectory["context"]["model_calls"], 2);
        assert_eq!(trajectory["context"]["first_call_tokens"], 110);
        assert_eq!(trajectory["context"]["max_call_tokens"], 310);
        assert_eq!(trajectory["context"]["mean_call_tokens"], 210.0);
        assert_eq!(trajectory["tool_search_calls"], 1);
        assert_eq!(trajectory["failures"]["errors_by_source"]["tokensave"], 2);
        assert_eq!(
            trajectory["failures"]["errors_by_source"]["native_retrieval"],
            0
        );
        // The second failure had no later call to the same tool.
        assert_eq!(trajectory["failures"]["retries_after_error"], 1);
        let sources = &trajectory["response_sizes"]["by_source"];
        assert_eq!(sources["tokensave"]["total_bytes"], 10);
        assert_eq!(sources["tokensave"]["estimated_tokens_at_4_bytes"], 3);
        assert_eq!(sources["native_retrieval"]["total_bytes"], 5);
        assert_eq!(sources["other"]["results"], 1);

        // A call without usage leaves the aggregates unset.
        trace.observe(json!({"type": "assistant", "message": {"id": "m3"}}), 3);
        let context = trace.context();
        assert_eq!(context["unmeasured_model_calls"], 1);
        assert_eq!(context["first_call_tokens"], 110);
        assert!(context["max_call_tokens"].is_null());
    }

    #[test]
    fn unavailable_response_sizes_are_null() {
        let empty = Trace::default().response_sizes();
        assert_eq!(empty["total_bytes"], 0);
        assert!(empty["max_bytes"].is_null());

        // Records written before response sizes were added.
        let mut old = Trace::default();
        call(&mut old, "a", "Read");
        result(&mut old, "a", json!("text"), Value::Null);
        let event = old.events.last_mut().unwrap().as_object_mut().unwrap();
        event.retain(|key, _| !key.ends_with("_bytes"));
        let sizes = old.response_sizes();
        assert_eq!(sizes["unmeasured_results"], 1);
        assert!(sizes["total_bytes"].is_null());
        assert!(sizes["by_tool"]["Read"]["p95_bytes"].is_null());
    }

    #[test]
    fn flags_fewer_retrieval_calls_with_more_input() {
        let record = |arm, calls: &[&str], tokens: u64| {
            let mut metrics = Trace::default();
            for (index, name) in calls.iter().enumerate() {
                let id = index.to_string();
                call(&mut metrics, &id, name);
                result(
                    &mut metrics,
                    &id,
                    json!("x".repeat(10 * calls.len())),
                    Value::Null,
                );
            }
            metrics.input_tokens = Some(tokens);
            metrics.cache_read_tokens = Some(0);
            metrics.cache_creation_tokens = Some(0);
            Record {
                trial: super::super::Trial { repetition: 0, arm },
                outcome: "pass".into(),
                index_ms: None,
                charged_cents: 0,
                answer_score: None,
                test_score: None,
                metrics,
            }
        };
        let baseline = record(Arm::Baseline, &["Grep", "Read"], 100);
        let search = ["mcp__tokensave__tokensave_search"];
        let larger = delta(&baseline, &record(Arm::Tokensave, &search, 150));
        assert_eq!(larger["retrieval_calls"], -1);
        assert_eq!(larger["response_total_bytes"], -30);
        assert_eq!(larger["response_max_bytes"], -10);
        assert_eq!(larger["fewer_retrieval_calls_more_input"], true);
        let smaller = delta(&baseline, &record(Arm::Tokensave, &search, 50));
        assert_eq!(smaller["fewer_retrieval_calls_more_input"], false);
        let mut unknown = record(Arm::Tokensave, &search, 50);
        unknown.metrics.input_tokens = None;
        assert!(delta(&baseline, &unknown)["fewer_retrieval_calls_more_input"].is_null());
    }
}
