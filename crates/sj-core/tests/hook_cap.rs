//! ADAPT scenarios from specjutsu/changes/claude-hook-additional-context: the warning
//! context printed to the agent has a size cap.

use proptest::prelude::*;
use sj_core::hook::warn_output;

const CAP: usize = 10_000;

fn reason() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "[a-z\"\\\\\n\u{e9}\u{1f600}]{0,50}",
        "[a-z\u{1f600}\"\\\\]{0,3000}",
    ]
}

proptest! {
    // spec: ADAPT-057
    #[test]
    fn adapt_057_context_is_capped_at_10000_chars_and_stdout_is_valid_json(
        reasons in proptest::collection::vec(reason(), 0..12)
    ) {
        let out = warn_output(&reasons);
        let v: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
        let ctx = v["hookSpecificOutput"]["additionalContext"].as_str().expect("string");
        prop_assert!(ctx.chars().count() <= CAP);
        let full = reasons
            .iter()
            .map(|r| format!("specjutsu: {r}"))
            .collect::<Vec<_>>()
            .join("\n");
        if full.chars().count() <= CAP {
            prop_assert_eq!(ctx, full.as_str());
        } else {
            prop_assert!(ctx.ends_with('…'));
        }
    }
}
