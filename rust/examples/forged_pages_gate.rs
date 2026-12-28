//! Runnable Forged Pages jury scoring and gating example.
//!
//! Run from a clone with `cargo run --quiet --example forged_pages_gate`.

use std::path::Path;

use grandjury::gate::{evaluate_gate, parse_exact_share, render_gate_lines, GatePolicy};
use grandjury::polls::{load_poll_file, load_prices_file};
use grandjury::score::{load_answer_key_file, render_score_lines, score_polls};

fn main() {
    let dir = Path::new("examples/forged-pages");
    let mut polls = Vec::new();
    for idx in 1..=20 {
        let path = dir.join(format!("poll-{:02}.json", idx));
        let (poll, defects) = load_poll_file(&path);
        assert!(defects.is_empty(), "defects in {:?}", path);
        polls.push(poll.expect("valid poll"));
    }
    let (key, k_defects) = load_answer_key_file(&dir.join("answer-key.json"));
    assert!(k_defects.is_empty());
    let (prices, p_defects) = load_prices_file(&dir.join("prices.json"));
    assert!(p_defects.is_empty());

    let report = score_polls(&polls, &key.expect("valid key"), prices.as_ref())
        .expect("score computes");
    for line in render_score_lines(&report) {
        println!("{}", line);
    }

    println!();
    let policy = GatePolicy {
        min_valid: Some(6),
        min_share: parse_exact_share("3/4"),
        require_accord: true,
        ..GatePolicy::default()
    };
    let verdict = evaluate_gate(&polls[8], &policy).expect("gate computes");
    for line in render_gate_lines(&verdict) {
        println!("{}", line);
    }
    assert!(verdict.passed);
}
