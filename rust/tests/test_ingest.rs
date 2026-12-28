//! Integration tests for multi-route envelope ingestion (`LAUNCH-2`).

mod shared;

use grandjury::ingest::{
    ingest_envelopes_dir, load_question_spec_file, load_question_spec_text, render_poll_json, Route,
};
use grandjury::json::parse;
use grandjury::polls::load_poll_text;
use grandjury::pytext::PText;
use grandjury::seats::{
    response_from_anthropic_envelope, response_from_direct_envelope, response_from_envelope_auto,
    response_from_gemini_envelope,
};
use shared::*;

#[test]
fn question_spec_loader_names_every_defect() {
    let bad = r#"{"question": "", "answers": ["only"], "extra": 1}"#;
    let (spec, defects) = load_question_spec_text(bad);
    assert!(spec.is_none());
    assert!(defects.contains(&"field question is empty".to_string()));
    assert!(defects.contains(&"field answers holds fewer than two answers".to_string()));
}

#[test]
fn question_spec_loader_refuses_duplicate_and_multiline_answers() {
    let bad = r#"{"question": "Line1\nLine2", "answers": ["yes", "yes", "bad\rline"]}"#;
    let (spec, defects) = load_question_spec_text(bad);
    assert!(spec.is_none());
    assert!(defects.contains(&"field question holds a newline".to_string()));
    assert!(defects.contains(&"duplicate answer yes".to_string()));
    assert!(defects.contains(&"answer 2 holds a newline".to_string()));
}

#[test]
fn anthropic_envelope_normalizes_and_abstains_at_boundary() {
    let valid_env = parse(
        r#"{"model": "anthropic-test", "content": [{"type": "thinking", "text": "ignored"}, {"type": "text", "text": "{\"choice\": \"forged\", \"confidence\": 0.5, \"probabilities\": {\"forged\": 0.5, \"authentic\": 0.5}}"}]}"#,
    )
    .unwrap();
    let res = response_from_anthropic_envelope(&PText::from("seat-a"), &valid_env).unwrap();
    assert!(!res.abstained);
    assert_eq!(res.answer.to_string(), "forged");
    assert_eq!(res.model.to_string(), "anthropic-test");

    let abstain_env = parse(
        r#"{"model": "anthropic-test", "content": [{"type": "text", "text": "{\"choice\": \"forged\", \"confidence\": 0.499999, \"probabilities\": {\"forged\": 0.499999, \"authentic\": 0.500001}}"}]}"#,
    )
    .unwrap();
    let abs = response_from_anthropic_envelope(&PText::from("seat-b"), &abstain_env).unwrap();
    assert!(abs.abstained);
    assert!(abs.reason.to_string().ends_with("and abstained"));
}

#[test]
fn gemini_and_direct_envelopes_normalize_cleanly() {
    let gemini = parse(
        r#"{"modelVersion": "gemini-test", "candidates": [{"content": {"parts": [{"text": "{\"choice\": \"authentic\", \"confidence\": 0.8, \"probabilities\": {\"authentic\": 0.8, \"forged\": 0.2}}"}]}}]}"#,
    )
    .unwrap();
    let g_res = response_from_gemini_envelope(&PText::from("g-1"), &gemini).unwrap();
    assert_eq!(g_res.model.to_string(), "gemini-test");
    assert_eq!(g_res.answer.to_string(), "authentic");
    assert!(!g_res.abstained);

    let direct = parse(
        r#"{"model": "direct-test", "choice": "forged", "confidence": 0.25, "probabilities": {"forged": 0.25, "authentic": 0.75}}"#,
    )
    .unwrap();
    let d_res = response_from_direct_envelope(&PText::from("d-1"), &direct).unwrap();
    assert_eq!(d_res.model.to_string(), "direct-test");
    assert!(d_res.abstained);

    let auto = response_from_envelope_auto(&PText::from("d-1"), &direct).unwrap();
    assert_eq!(auto, d_res);
}

#[test]
fn ingest_dir_skips_failed_envelopes_and_emits_valid_poll() {
    let scratch = TempDir::new("ingest-dir");
    let spec_path = scratch.write(
        "question.json",
        r#"{"question": "Is snippet clean?", "answers": ["authentic", "forged"]}"#,
    );
    let env_dir = scratch.path.join("envelopes");
    std::fs::create_dir_all(&env_dir).unwrap();
    // Write out of lexicographic order to pin deterministic sorted output.
    std::fs::write(
        env_dir.join("03-abstain.json"),
        r#"{"model": "direct-m", "choice": "authentic", "confidence": 0.2, "probabilities": {"authentic": 0.2, "forged": 0.8}}"#,
    )
    .unwrap();
    std::fs::write(env_dir.join("02-broken.json"), "not json at all").unwrap();
    std::fs::write(
        env_dir.join("01-good.json"),
        r#"{"model": "direct-m", "choice": "forged", "confidence": 0.9, "probabilities": {"forged": 0.9, "authentic": 0.1}}"#,
    )
    .unwrap();

    let (spec, defects) = load_question_spec_file(&spec_path);
    assert!(defects.is_empty());
    let report = ingest_envelopes_dir(&spec.unwrap(), &env_dir, Route::Auto).unwrap();
    assert_eq!(report.attempted, 3);
    assert_eq!(report.recorded, 2);
    assert_eq!(report.abstained, 1);
    assert_eq!(report.failed, 1);
    assert_eq!(report.failed_files, vec!["02-broken.json".to_string()]);
    let jurors: Vec<String> = report
        .poll
        .responses
        .iter()
        .map(|r| r.juror.display())
        .collect();
    assert_eq!(jurors, vec!["01-good", "03-abstain"]);

    let (stdout, stderr, code) = run_cli(&["ingest", &path_arg(&spec_path), &path_arg(&env_dir)]);
    assert_eq!(code, 0);
    assert!(stderr.contains("failed file, 02-broken.json"));
    let (cli_poll, cli_defects) = load_poll_text(&stdout);
    assert!(cli_defects.is_empty());
    assert_eq!(cli_poll.unwrap(), report.poll);

    let json = render_poll_json(&report.poll);
    let (roundtrip, rt_defects) = load_poll_text(&json);
    assert!(rt_defects.is_empty());
    assert_eq!(roundtrip.unwrap(), report.poll);
}

#[test]
fn cli_ingest_normalizes_shipped_sample_envelopes() {
    let env_dir = examples().join("forged-pages/sample-envelopes");
    let q_path = examples().join("forged-pages/sample-question.json");
    let scratch = TempDir::new("ingest-cli-out");
    let out_path = scratch.path.join("poll.json");

    let (stdout, stderr, code) = run_cli(&[
        "ingest",
        &path_arg(&q_path),
        &path_arg(&env_dir),
        "--route",
        "auto",
        "--out",
        &path_arg(&out_path),
    ]);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("attempted, 4"));
    assert!(stdout.contains("recorded, 4"));
    assert!(stdout.contains("abstained, 1"));
    assert!(stdout.contains("failed, 0"));

    let written = read_text(&out_path);
    let (poll, defects) = load_poll_text(&written);
    assert!(defects.is_empty());
    assert_eq!(poll.unwrap().responses.len(), 4);
}

#[test]
fn ingest_explicit_route_skips_mismatched_and_handles_missing_dir_and_bad_utf8() {
    let scratch = TempDir::new("ingest-edge");
    let spec_path = scratch.write(
        "question.json",
        r#"{"question": "Check?", "answers": ["yes", "no"]}"#,
    );
    let env_dir = scratch.path.join("envs");
    std::fs::create_dir_all(&env_dir).unwrap();
    std::fs::write(
        env_dir.join("chat-only.json"),
        r#"{"model": "chat-m", "choices": [{"message": {"content": "{\"choice\": \"yes\", \"confidence\": 0.9, \"probabilities\": {\"yes\": 0.9, \"no\": 0.1}}"}}]}"#,
    )
    .unwrap();
    let (spec, defects) = load_question_spec_file(&spec_path);
    assert!(defects.is_empty());
    let report = ingest_envelopes_dir(&spec.unwrap(), &env_dir, Route::Jev).unwrap();
    assert_eq!(report.attempted, 1);
    assert_eq!(report.recorded, 0);
    assert_eq!(report.failed, 1);
    assert_eq!(report.failed_files, vec!["chat-only.json".to_string()]);

    let missing_dir = scratch.path.join("does-not-exist");
    let (out, _, code) = run_cli(&["ingest", &path_arg(&spec_path), &path_arg(&missing_dir)]);
    assert_eq!(code, 1);
    assert!(out.contains("invalid ingest"));
    assert!(out.contains("defect directory cannot be read"));

    let bad_utf8 = scratch.path.join("bad-utf8.json");
    std::fs::write(&bad_utf8, [0xff, 0xfe, 0xfd]).unwrap();
    let (out, _, code) = run_cli(&["ingest", &path_arg(&bad_utf8), &path_arg(&env_dir)]);
    assert_eq!(code, 1);
    assert!(out.contains("defect file is not valid UTF-8"));

    let (_, err, flag_code) = run_cli(&[
        "ingest",
        &path_arg(&spec_path),
        &path_arg(&env_dir),
        "--out",
        "--route",
    ]);
    assert_eq!(flag_code, 2);
    assert!(err.contains("argument --out: expected one argument"));
}

#[test]
fn gemini_envelope_skips_thought_parts() {
    let gemini = parse(
        r#"{"modelVersion": "gemini-think", "candidates": [{"content": {"parts": [{"thought": true, "text": "internal reasoning"}, {"text": "{\"choice\": \"forged\", \"confidence\": 0.8, \"probabilities\": {\"forged\": 0.8, \"authentic\": 0.2}}"}]}}]}"#,
    )
    .unwrap();
    let res = response_from_gemini_envelope(&PText::from("g-think"), &gemini).unwrap();
    assert_eq!(res.model.to_string(), "gemini-think");
    assert_eq!(res.answer.to_string(), "forged");
    assert!(!res.abstained);
}

#[cfg(target_os = "linux")]
#[test]
fn ingest_dir_refuses_non_utf8_json_filename() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let scratch = TempDir::new("ingest-non-utf8-name");
    let spec_path = scratch.write(
        "question.json",
        r#"{"question": "Check?", "answers": ["yes", "no"]}"#,
    );
    let env_dir = scratch.path.join("envs");
    std::fs::create_dir_all(&env_dir).unwrap();
    let bad_name = OsStr::from_bytes(b"bad-\xff.json");
    std::fs::write(env_dir.join(bad_name), r#"{}"#).unwrap();

    let (spec, defects) = load_question_spec_file(&spec_path);
    assert!(defects.is_empty());
    let err = ingest_envelopes_dir(&spec.unwrap(), &env_dir, Route::Auto).unwrap_err();
    assert_eq!(
        err,
        vec!["an envelope filename is not valid UTF-8".to_string()]
    );
}
