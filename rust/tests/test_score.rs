//! Integration tests for ground-truth scoring and the Forged
//! Pages benchmark (`LAUNCH-4` and `LAUNCH-6`).

mod shared;

use grandjury::json::parse;
use grandjury::polls::load_poll_file;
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
    assert_eq!(
        report.accord.overall.accuracy,
        Ratio::from(BigInt::from(1))
    );
}

#[test]
fn cli_score_supports_single_poll_and_json_output() {
    let poll = examples().join("forged-pages/poll-09.json");
    let key = examples().join("forged-pages/answer-key.json");
    let (stdout, stderr, code) =
        run_cli(&["score", &path_arg(&poll), &path_arg(&key), "--json"]);
    assert_eq!(code, 0, "stderr: {}", stderr);
    let parsed = parse(&stdout).unwrap();
    assert_eq!(parsed.get("questions").is_some(), true);
    assert_eq!(parsed.get("pooled").is_some(), true);
    assert_eq!(parsed.get("accord").is_some(), true);
}
