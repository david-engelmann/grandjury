//! Minimal library example for `grandjury`.
//!
//! Run from a clone with `cargo run --quiet --example quickstart`.

use grandjury::polls::{cost_lines, load_poll_text, load_prices_text, render_tally_lines};

fn main() {
    let poll_json = r#"{
  "question": "Which migration strategy carries lower rollback risk?",
  "answers": ["expand and contract", "offline table swap"],
  "responses": [
    {"juror": "seat-1", "model": "model-a", "answer": "expand and contract", "reason": "Readers stay online throughout"},
    {"juror": "seat-2", "model": "model-b", "answer": "expand and contract", "reason": "Dual writes allow instant cutback"},
    {"juror": "seat-3", "model": "model-a", "answer": "offline table swap", "abstained": true, "reason": "Insufficient lock contention data"}
  ]
}"#;
    let prices_json = r#"{"prices": {"model-a": "0.000015", "model-b": "0.000020"}}"#;

    let (poll, p_def) = load_poll_text(poll_json);
    let (prices, c_def) = load_prices_text(prices_json);
    assert!(p_def.is_empty() && c_def.is_empty());
    let poll = poll.expect("valid poll");
    let prices = prices.expect("valid prices");

    for line in render_tally_lines(&poll).expect("tally renders") {
        println!("{}", line);
    }
    for line in cost_lines(&poll, &prices)
        .expect("cost computes")
        .expect("within working precision")
    {
        println!("{}", line);
    }
}
