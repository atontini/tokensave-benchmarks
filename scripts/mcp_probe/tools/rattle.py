"""Probes for the pinned upstream Rattle examples."""

EXPR_COMPILER = "exprc/src/lib.rt::compile"
EVALUATOR = "exprc/src/evaluate.rt::evaluate"


def probes_for(_discovered):
    return {
        "tokensave_search": [
            {"query": name} for name in ("compile", "evaluate", "interpret", "encode", "Expr")
        ],
        "tokensave_context": [
            {"task": "How does compile call evaluate and link in the expression compiler?"},
            {"task": "How does the Rattle expression compiler encode its instructions?"},
        ],
        "tokensave_callers": [{"symbol": EVALUATOR, "max_depth": 1}],
        "tokensave_callees": [{"symbol": EXPR_COMPILER, "max_depth": 1}],
    }
