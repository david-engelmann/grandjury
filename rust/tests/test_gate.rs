//! Integration tests for deterministic policy gating and `--json`
//! output (`LAUNCH-3` and `LAUNCH-5`).

mod shared;

use grandjury::gate::{evaluate_gate, parse_exact_share, GatePolicy};
use grandjury::json::{parse, JsonValue};
use grandjury::polls::{Poll, Response};
use num_bigint::BigInt;
use num_rational::Ratio;
use shared::*;

#[test]
fn parse_exact_share_accepts_fractions_and_decimals_and_refuses_bad_values() {
    assert_eq!(
        parse_exact_share("2/3"),
        Some(Ratio::new(BigInt::from(2), BigInt::from(3)))
    );
    assert_eq!(
        parse_exact_share("0.75"),
        Some(Ratio::new(BigInt::from(3), BigInt::from(4)))
    );
    assert_eq!(parse_exact_share("0"), Some(Ratio::from(BigInt::from(0))));
    assert_eq!(parse_exact_share("1"), Some(Ratio::from(BigInt::from(1))));
    assert_eq!(parse_exact_share("1.0"), Some(Ratio::from(BigInt::from(1))));
    assert_eq!(parse_exact_share("3/2"), None);
    assert_eq!(parse_exact_share("1/0"), None);
    assert_eq!(parse_exact_share("-0.5"), None);
    assert_eq!(parse_exact_share(" 0.5"), None);
    assert_eq!(parse_exact_share("abc"), None);
    assert_eq!(parse_exact_share("1."), None);
}

#[test]
fn gate_accumulates_every_failed_policy_rule() {
    let poll = Poll::new(
        "Is this diff safe?",
        &["safe", "unsafe"],
        vec![
            Response::new("a1", "alpha", "safe", "ok"),
            Response::new("b1", "beta", "unsafe", "bug"),
            Response::abstained("c1", "gamma", "unsafe", "low confidence"),
            Response::new("d1", "delta", "other", "bad label"),
        ],
    );
    let policy = GatePolicy {
        min_valid: Some(3),
        min_margin: Some(2),
        min_share: parse_exact_share("2/3"),
        max_abstained: Some(0),
        max_spoiled: Some(0),
        require_plurality: true,
        require_accord: true,
    };
    let report = evaluate_gate(&poll, &policy).unwrap();
    assert!(!report.passed);
    assert_eq!(report.plurality, None);
    assert_eq!(report.failures.len(), 7);
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("valid 2 is below min-valid 3")));
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("abstained 1 exceeds max-abstained 0")));
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("spoiled 1 exceeds max-spoiled 0")));
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("no standing plurality")));
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("margin not counted is below min-margin 2")));
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("top share not counted is below min-share 2/3")));
    assert!(report
        .failures
        .iter()
        .any(|f| f.contains("cross-model accord not met")));
}

#[test]
fn cli_gate_returns_zero_on_pass_three_on_fail_and_valid_json() {
    let consensus = examples().join("forged-pages/poll-09.json");
    let (stdout, stderr, code) = run_cli(&[
        "gate",
        &path_arg(&consensus),
        "--min-valid",
        "6",
        "--min-margin",
        "4",
        "--min-share",
        "3/4",
        "--require-plurality",
        "--require-accord",
        "--json",
    ]);
    assert_eq!(code, 0, "stderr: {}", stderr);
    let parsed = parse(&stdout).unwrap();
    assert!(matches!(parsed.get("passed"), Some(JsonValue::Bool(true))));
    assert!(matches!(parsed.get("accord"), Some(JsonValue::Bool(true))));

    let contested = examples().join("forged-pages/poll-01.json");
    let (fail_out, _, fail_code) = run_cli(&[
        "gate",
        &path_arg(&contested),
        "--require-accord",
        "--min-margin",
        "6",
    ]);
    assert_eq!(fail_code, 3);
    assert!(fail_out.contains("gate, fail"));
    assert!(fail_out.contains("failure, margin"));
    assert!(fail_out.contains("failure, cross-model accord not met"));
}

#[test]
fn cli_gate_returns_two_on_bad_flag_and_one_on_bad_poll() {
    let scratch = TempDir::new("gate-errors");
    let bad = scratch.write("bad.json", "{not json");
    let (_, _, code_bad) = run_cli(&["gate", &path_arg(&bad)]);
    assert_eq!(code_bad, 1);

    let poll = examples().join("forged-pages/poll-09.json");
    let (_, err, code_usage) = run_cli(&["gate", &path_arg(&poll), "--min-share", "2/1"]);
    assert_eq!(code_usage, 2);
    assert!(err.contains("invalid exact share"));
}

#[test]
fn cli_json_mode_works_on_tally_cost_and_agreement() {
    let poll = examples().join("recorded_poll.json");
    let prices = examples().join("prices.json");

    let (t_out, _, t_code) = run_cli(&["tally", &path_arg(&poll), "--json"]);
    assert_eq!(t_code, 0);
    let t_json = parse(&t_out).unwrap();
    assert!(t_json.get("valid").is_some());
    assert!(t_json.get("abstained").is_some());

    let (c_out, _, c_code) = run_cli(&["cost", &path_arg(&poll), &path_arg(&prices), "--json"]);
    assert_eq!(c_code, 0);
    let c_json = parse(&c_out).unwrap();
    assert_eq!(
        match c_json.get("priced_dollars") {
            Some(JsonValue::Str(s)) => Some(s.display()),
            _ => None,
        },
        Some("0.002600".to_string())
    );

    let (a_out, _, a_code) = run_cli(&["agreement", &path_arg(&poll), "--json"]);
    assert_eq!(a_code, 0);
    let a_json = parse(&a_out).unwrap();
    assert!(a_json.get("polls").and_then(|v| v.as_array()).is_some());
}
