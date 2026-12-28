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

#[test]
fn gate_refuses_empty_poll_and_single_model_accord_and_checks_exact_share() {
    let empty = Poll::new("Empty poll?", &["yes", "no"], vec![]);
    let empty_policy = GatePolicy {
        min_valid: Some(1),
        require_plurality: true,
        ..GatePolicy::default()
    };
    let empty_report = evaluate_gate(&empty, &empty_policy).unwrap();
    assert!(!empty_report.passed);
    assert!(empty_report
        .failures
        .iter()
        .any(|f| f.contains("valid 0 is below min-valid 1")));
    assert!(empty_report
        .failures
        .iter()
        .any(|f| f.contains("no standing plurality")));

    let scratch = TempDir::new("gate-edge-cases");
    let single_model = Poll::new(
        "Single model panel?",
        &["yes", "no"],
        vec![
            Response::new("s1", "only-model", "yes", "r1"),
            Response::new("s2", "only-model", "yes", "r2"),
            Response::new("s3", "only-model", "yes", "r3"),
        ],
    );
    let single_path = scratch.write(
        "single.json",
        &grandjury::ingest::render_poll_json(&single_model),
    );
    let (out, _, code) = run_cli(&[
        "gate",
        &path_arg(&single_path),
        "--require-accord",
        "--json",
    ]);
    assert_eq!(code, 3);
    let parsed = parse(&out).unwrap();
    assert!(matches!(parsed.get("passed"), Some(JsonValue::Bool(false))));
    assert!(matches!(parsed.get("accord"), Some(JsonValue::Bool(false))));
    assert!(!parsed
        .get("failures")
        .and_then(|v| v.as_array())
        .unwrap()
        .is_empty());

    let one_third = Poll::new(
        "Exact one-third split?",
        &["a", "b", "c", "d"],
        vec![
            Response::new("j1", "m1", "a", "r1"),
            Response::new("j2", "m2", "a", "r2"),
            Response::new("j3", "m1", "b", "r3"),
            Response::new("j4", "m2", "c", "r4"),
            Response::new("j5", "m3", "d", "r5"),
            Response::new("j6", "m3", "b", "r6"),
        ],
    );
    // Counts: a=2, b=2, c=1, d=1 -> tied at top, no plurality.
    let tie_report = evaluate_gate(
        &one_third,
        &GatePolicy {
            min_share: parse_exact_share("1/3"),
            ..GatePolicy::default()
        },
    )
    .unwrap();
    assert!(!tie_report.passed);

    let strict_third = Poll::new(
        "Strict plurality at exact 1/2?",
        &["a", "b", "c"],
        vec![
            Response::new("j1", "m1", "a", "r1"),
            Response::new("j2", "m2", "a", "r2"),
            Response::new("j3", "m1", "b", "r3"),
            Response::new("j4", "m2", "c", "r4"),
        ],
    );
    let pass_half = evaluate_gate(
        &strict_third,
        &GatePolicy {
            min_share: parse_exact_share("1/2"),
            ..GatePolicy::default()
        },
    )
    .unwrap();
    assert!(pass_half.passed);
    let fail_two_thirds = evaluate_gate(
        &strict_third,
        &GatePolicy {
            min_share: parse_exact_share("2/3"),
            ..GatePolicy::default()
        },
    )
    .unwrap();
    assert!(!fail_two_thirds.passed);
}

#[test]
fn gate_checks_exact_equality_boundaries_for_every_count_threshold() {
    // valid=4 (a=3, b=1 -> margin=2), abstained=1, spoiled=1
    let poll = Poll::new(
        "Boundary test?",
        &["a", "b"],
        vec![
            Response::new("j1", "m1", "a", "r1"),
            Response::new("j2", "m2", "a", "r2"),
            Response::new("j3", "m1", "a", "r3"),
            Response::new("j4", "m2", "b", "r4"),
            Response::abstained("j5", "m3", "b", "unsure"),
            Response::new("j6", "m3", "invalid", "bad"),
        ],
    );
    let exact_policy = GatePolicy {
        min_valid: Some(4),
        min_margin: Some(2),
        min_share: parse_exact_share("3/4"),
        max_abstained: Some(1),
        max_spoiled: Some(1),
        require_plurality: true,
        require_accord: false,
    };
    let exact_report = evaluate_gate(&poll, &exact_policy).unwrap();
    assert!(exact_report.passed, "failures: {:?}", exact_report.failures);

    let fail_valid = evaluate_gate(
        &poll,
        &GatePolicy {
            min_valid: Some(5),
            ..exact_policy.clone()
        },
    )
    .unwrap();
    assert!(!fail_valid.passed);
    assert!(fail_valid
        .failures
        .iter()
        .any(|f| f.contains("min-valid 5")));

    let fail_margin = evaluate_gate(
        &poll,
        &GatePolicy {
            min_margin: Some(3),
            ..exact_policy.clone()
        },
    )
    .unwrap();
    assert!(!fail_margin.passed);
    assert!(fail_margin
        .failures
        .iter()
        .any(|f| f.contains("min-margin 3")));

    let fail_abstained = evaluate_gate(
        &poll,
        &GatePolicy {
            max_abstained: Some(0),
            ..exact_policy.clone()
        },
    )
    .unwrap();
    assert!(!fail_abstained.passed);
    assert!(fail_abstained
        .failures
        .iter()
        .any(|f| f.contains("max-abstained 0")));

    let fail_spoiled = evaluate_gate(
        &poll,
        &GatePolicy {
            max_spoiled: Some(0),
            ..exact_policy
        },
    )
    .unwrap();
    assert!(!fail_spoiled.passed);
    assert!(fail_spoiled
        .failures
        .iter()
        .any(|f| f.contains("max-spoiled 0")));
}
