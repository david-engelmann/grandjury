//! Integration tests for ground-truth scoring and the Forged
//! Pages benchmark (`LAUNCH-4` and `LAUNCH-6`).

mod shared;

use grandjury::json::{parse, JsonValue};
use grandjury::polls::{load_poll_file, Poll, Response};
use grandjury::score::{load_answer_key_file, load_answer_key_text, score_polls};
use num_bigint::BigInt;
use num_rational::Ratio;
use shared::*;

#[test]
fn answer_key_loader_refuses_malformed_and_non_utf8_files() {
    let bad = r#"{"entries": [{"question": "Q1", "expected": ""}, {"question": "Q1", "expected": "yes"}]}"#;
    let (key, defects) = load_answer_key_text(bad);
    assert!(key.is_none());
    assert!(defects.contains(&"entry 0 field expected is empty".to_string()));
    assert!(defects.contains(&"duplicate question Q1".to_string()));

    let scratch = TempDir::new("score-non-utf8");
    let raw = scratch.path.join("key.json");
    std::fs::write(&raw, [0xff, 0xfe, 0xfd]).unwrap();
    let (key, defects) = load_answer_key_file(&raw);
    assert!(key.is_none());
    assert_eq!(defects, vec!["file is not valid UTF-8".to_string()]);
}

#[test]
fn forged_pages_benchmark_matches_golden_and_jury_beats_every_model() {
    let dir = examples().join("forged-pages");
    let key = dir.join("answer-key.json");
    let prices = dir.join("prices.json");
    let (stdout, stderr, code) = run_cli(&[
        "score",
        &path_arg(&dir),
        &path_arg(&key),
        "--prices",
        &path_arg(&prices),
    ]);
    assert_eq!(code, 0, "stderr: {}", stderr);
    let golden = read_text(&examples().join("forged-pages-score-golden.txt"));
    assert_eq!(stdout, golden);

    let mut polls = Vec::new();
    for idx in 1..=20 {
        let (poll, defects) = load_poll_file(&dir.join(format!("poll-{:02}.json", idx)));
        assert!(defects.is_empty(), "poll-{:02} defects: {:?}", idx, defects);
        polls.push(poll.unwrap());
    }
    let (parsed_key, k_defects) = load_answer_key_file(&key);
    assert!(k_defects.is_empty());
    let report = score_polls(&polls, &parsed_key.unwrap(), None).unwrap();

    let forged_err = |card: &grandjury::score::Scorecard| {
        card.categories
            .iter()
            .find(|c| c.label == "forged")
            .unwrap()
            .wrong
    };
    let min_single_forged = report.models.iter().map(forged_err).min().unwrap();
    assert!(
        forged_err(&report.pooled) < min_single_forged,
        "pooled forged errors ({}) must beat best single model ({})",
        forged_err(&report.pooled),
        min_single_forged
    );
    assert!(
        forged_err(&report.accord) < min_single_forged,
        "accord forged errors ({}) must beat best single model ({})",
        forged_err(&report.accord),
        min_single_forged
    );
    assert_eq!(forged_err(&report.accord), 0);
    assert_eq!(report.accord.overall.accuracy, Ratio::from(BigInt::from(1)));
}

#[test]
fn cli_score_supports_single_poll_and_json_output() {
    let poll = examples().join("forged-pages/poll-09.json");
    let key = examples().join("forged-pages/answer-key.json");
    let (stdout, stderr, code) = run_cli(&["score", &path_arg(&poll), &path_arg(&key), "--json"]);
    assert_eq!(code, 0, "stderr: {}", stderr);
    let parsed = parse(&stdout).unwrap();
    assert!(parsed.get("questions").is_some());
    assert!(parsed.get("pooled").is_some());
    assert!(parsed.get("accord").is_some());
}

#[test]
fn score_refuses_duplicate_questions_missing_keys_and_bad_prices() {
    let p1 = Poll::new(
        "Q dup?",
        &["yes", "no"],
        vec![Response::new("j1", "m1", "yes", "r1")],
    );
    let (key, defects) =
        load_answer_key_text(r#"{"entries": [{"question": "Q dup?", "expected": "yes"}]}"#);
    assert!(defects.is_empty());
    let key = key.unwrap();

    let dup_err = score_polls(&[p1.clone(), p1.clone()], &key, None).unwrap_err();
    assert!(dup_err.contains("duplicate question Q dup?"));

    let unknown = Poll::new(
        "Q unknown?",
        &["yes", "no"],
        vec![Response::new("j1", "m1", "yes", "r1")],
    );
    let missing_err = score_polls(&[unknown], &key, None).unwrap_err();
    assert!(missing_err.contains("question not in answer key Q unknown?"));

    // Single-model poll leaves accord jury abstained.
    let single_report = score_polls(&[p1], &key, None).unwrap();
    assert_eq!(single_report.accord.overall.answered, 0);
    assert_eq!(single_report.accord.overall.abstained_or_tied, 1);

    // Malformed price table exits 1 on CLI.
    let scratch = TempDir::new("score-bad-prices");
    let bad_prices = scratch.write("prices.json", r#"{"prices": {"m1": "not-a-price"}}"#);
    let dir = examples().join("forged-pages");
    let (out, _, code) = run_cli(&[
        "score",
        &path_arg(&dir),
        &path_arg(&dir.join("answer-key.json")),
        "--prices",
        &path_arg(&bad_prices),
    ]);
    assert_eq!(code, 1);
    assert!(out.contains("invalid price table"));
}

#[test]
fn cli_score_json_reports_exact_cost_per_correct_and_answered_error_rate() {
    let dir = examples().join("forged-pages");
    let (stdout, stderr, code) = run_cli(&[
        "score",
        &path_arg(&dir),
        &path_arg(&dir.join("answer-key.json")),
        "--prices",
        &path_arg(&dir.join("prices.json")),
        "--json",
    ]);
    assert_eq!(code, 0, "stderr: {}", stderr);
    let parsed = parse(&stdout).unwrap();
    let pooled = parsed.get("pooled").unwrap();
    let spend = pooled.get("spend").unwrap();
    assert_eq!(
        match spend.get("cost_per_correct") {
            Some(JsonValue::Str(s)) => Some(s.display()),
            _ => None,
        },
        Some("0.001105".to_string())
    );
    let pooled_aer = pooled
        .get("overall")
        .unwrap()
        .get("answered_error_rate")
        .unwrap();
    assert_eq!(
        match pooled_aer.get("exact") {
            Some(JsonValue::Str(s)) => Some(s.display()),
            _ => None,
        },
        Some("1/20".to_string())
    );
    // model-beta abstained on 1 of 20 questions and got 4 wrong:
    // error_rate = 1/5, answered_error_rate = 4/19.
    let models = parsed.get("models").and_then(|v| v.as_array()).unwrap();
    let beta = models
        .iter()
        .find(|m| matches!(m.get("name"), Some(JsonValue::Str(s)) if s.display() == "model-beta"))
        .unwrap();
    let beta_overall = beta.get("overall").unwrap();
    assert_eq!(
        match beta_overall.get("error_rate").and_then(|v| v.get("exact")) {
            Some(JsonValue::Str(s)) => Some(s.display()),
            _ => None,
        },
        Some("1/5".to_string())
    );
    assert_eq!(
        match beta_overall
            .get("answered_error_rate")
            .and_then(|v| v.get("exact"))
        {
            Some(JsonValue::Str(s)) => Some(s.display()),
            _ => None,
        },
        Some("4/19".to_string())
    );

    let (_, err, flag_code) = run_cli(&[
        "score",
        &path_arg(&dir),
        &path_arg(&dir.join("answer-key.json")),
        "--prices",
        "--json",
    ]);
    assert_eq!(flag_code, 2);
    assert!(err.contains("argument --prices: expected one argument"));
}

#[test]
fn score_refuses_extreme_price_exponent_instead_of_oom() {
    let scratch = TempDir::new("score-huge-price");
    let huge_prices = scratch.write(
        "prices.json",
        r#"{"prices": {"m1": "1e999999999999999999"}}"#,
    );
    let (table, p_defects) = grandjury::polls::load_prices_file(&huge_prices);
    assert!(p_defects.is_empty());
    let poll = Poll::new(
        "Q huge?",
        &["yes", "no"],
        vec![Response::new("j1", "m1", "yes", "r1")],
    );
    let (key, k_defects) =
        load_answer_key_text(r#"{"entries": [{"question": "Q huge?", "expected": "yes"}]}"#);
    assert!(k_defects.is_empty());
    let err = score_polls(&[poll], &key.unwrap(), Some(&table.unwrap())).unwrap_err();
    assert!(err.contains("working limit"), "unexpected error: {}", err);
}
