use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Arm, Record};

const TOKENSAVE_TOOL_PREFIX: &str = "mcp__tokensave__";

fn is_native_retrieval(name: &str) -> bool {
    matches!(name, "Read" | "Grep" | "Glob")
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Trace {
    pub(super) wall_ms: u128,
    pub(super) exit_ok: bool,
    pub(super) timed_out: bool,
    pub(super) cost_usd: Option<f64>,
    pub(super) tokensave_calls: u64,
    model: Option<String>,
    success_result: bool,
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
                        self.events
                            .push(json!({"event": "assistant", "t_ms": t_ms}));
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
                    for block in blocks.iter().filter(|b| b["type"] == "tool_result") {
                        if let Some(call) = block["tool_use_id"]
                            .as_str()
                            .and_then(|id| self.calls.get(id))
                        {
                            self.events
                                .push(json!({"event": "tool_result", "call": call,
                                "t_ms": t_ms, "error": block["is_error"] == true}));
                        }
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

    pub(super) fn finished(&self) -> bool {
        self.exit_ok && !self.timed_out && self.success_result
    }

    pub(super) fn matches(&self, arm: Arm) -> bool {
        match arm {
            Arm::Baseline => {
                self.connected == Some(false)
                    && self.visible_tokensave_tools == 0
                    && self.tokensave_calls == 0
            }
            Arm::Tokensave => {
                self.connected == Some(true)
                    && (self.visible_tokensave_tools > 0 || self.tool_search)
            }
        }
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
        })
    }
}

pub(super) fn delta(a: &Record, b: &Record) -> Value {
    let pass_a = a.outcome == "pass";
    let pass_b = b.outcome == "pass";
    let (a, b) = (&a.metrics, &b.metrics);
    let count =
        |a: Option<u64>, b: Option<u64>| a.zip(b).map(|(a, b)| i128::from(b) - i128::from(a));
    json!({
        "success": i8::from(pass_b) - i8::from(pass_a),
        "wall_ms": (pass_a && pass_b).then_some(b.wall_ms as i128 - a.wall_ms as i128),
        "cost_usd": a.cost_usd.zip(b.cost_usd).map(|(a, b)| b - a),
        "input_tokens": count(a.input_tokens, b.input_tokens),
        "total_input_tokens": count(a.total_input_tokens(), b.total_input_tokens()),
        "output_tokens": count(a.output_tokens, b.output_tokens),
        "cache_read_tokens": count(a.cache_read_tokens, b.cache_read_tokens),
        "cache_creation_tokens": count(a.cache_creation_tokens, b.cache_creation_tokens),
        "native_retrieval_calls": count(Some(a.native_calls), Some(b.native_calls)),
        "native_retrieval_repeats": count(Some(a.native_repeats), Some(b.native_repeats)),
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
        assert!(trace.matches(Arm::Tokensave));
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
}
