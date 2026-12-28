//! Envelope ingestion into version 1 recorded poll files.
//!
//! Reads a question specification JSON file and a directory of
//! recorded decision model envelopes across Jev, OpenAI chat,
//! Anthropic Messages, Gemini generateContent, or direct JSON
//! decision payloads, applies the GJ-5 abstention rule, and
//! emits a validated version 1 poll JSON record.

use std::path::Path;

use crate::json::{dumps, parse, JsonValue};
use crate::polls::{load_poll_text, read_text_or_defect, Poll, Response};
use crate::pytext::PText;
use crate::seats::{
    response_from_anthropic_envelope, response_from_chat_envelope, response_from_direct_envelope,
    response_from_envelope_auto, response_from_gemini_envelope, response_from_jev_envelope,
};

/// Supported decision envelope routes for ingestion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Auto,
    Jev,
    Chat,
    Anthropic,
    Gemini,
    Direct,
}

impl Route {
    pub fn parse(name: &str) -> Option<Route> {
        match name {
            "auto" => Some(Route::Auto),
            "jev" => Some(Route::Jev),
            "chat" => Some(Route::Chat),
            "anthropic" => Some(Route::Anthropic),
            "gemini" => Some(Route::Gemini),
            "direct" => Some(Route::Direct),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Route::Auto => "auto",
            Route::Jev => "jev",
            Route::Chat => "chat",
            Route::Anthropic => "anthropic",
            Route::Gemini => "gemini",
            Route::Direct => "direct",
        }
    }
}

/// Validated question specification used to assemble a poll.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionSpec {
    pub question: PText,
    pub answers: Vec<PText>,
}

/// Outcome of ingesting a directory of recorded envelopes.
#[derive(Clone, Debug, PartialEq)]
pub struct IngestReport {
    pub poll: Poll,
    pub attempted: usize,
    pub recorded: usize,
    pub failed: usize,
    pub abstained: usize,
    pub failed_files: Vec<String>,
}

/// Parse a question specification JSON text, naming every
/// reachable defect.
pub fn load_question_spec_text(text: &str) -> (Option<QuestionSpec>, Vec<String>) {
    let data = match parse(text) {
        Ok(data) => data,
        Err(_) => return (None, vec!["input is not valid JSON".to_string()]),
    };
    if data.as_object().is_none() {
        return (None, vec!["input is not a JSON object".to_string()]);
    }
    let mut defects: Vec<String> = Vec::new();
    let mut question: Option<PText> = None;
    match data.get("question") {
        None => defects.push("missing field question".to_string()),
        Some(JsonValue::Str(value)) => {
            if value.is_empty() {
                defects.push("field question is empty".to_string());
            } else if value.holds_unpaired_surrogate() {
                defects.push("field question holds an unpaired surrogate".to_string());
            } else if value.holds_line_break() {
                defects.push("field question holds a newline".to_string());
            } else {
                question = Some(value.clone());
            }
        }
        Some(_) => defects.push("field question has the wrong type".to_string()),
    }
    let mut answers: Vec<PText> = Vec::new();
    match data.get("answers") {
        None => defects.push("missing field answers".to_string()),
        Some(JsonValue::Arr(items)) => {
            if items.len() < 2 {
                defects.push("field answers holds fewer than two answers".to_string());
            }
            for (index, item) in items.iter().enumerate() {
                match item {
                    JsonValue::Str(value) => {
                        if value.is_empty() {
                            defects.push(format!("answer {} is empty", index));
                        } else if value.holds_unpaired_surrogate() {
                            defects.push(format!("answer {} holds an unpaired surrogate", index));
                        } else if value.holds_line_break() {
                            defects.push(format!("answer {} holds a newline", index));
                        } else if answers.contains(value) {
                            defects.push(format!("duplicate answer {}", value.display()));
                        } else {
                            answers.push(value.clone());
                        }
                    }
                    _ => defects.push(format!("answer {} has the wrong type", index)),
                }
            }
        }
        Some(_) => defects.push("field answers has the wrong type".to_string()),
    }
    if !defects.is_empty() {
        return (None, defects);
    }
    (
        Some(QuestionSpec {
            question: question.expect("clean question"),
            answers,
        }),
        Vec::new(),
    )
}

/// Read a question specification file from disk under the GJ-49
/// UTF-8 and read failure parting.
pub fn load_question_spec_file(path: &Path) -> (Option<QuestionSpec>, Vec<String>) {
    let text = match read_text_or_defect(path) {
        Ok(text) => text,
        Err(defect) => return (None, vec![defect]),
    };
    load_question_spec_text(&text)
}

fn read_with_route(juror: &PText, envelope: &JsonValue, route: Route) -> Option<Response> {
    match route {
        Route::Auto => response_from_envelope_auto(juror, envelope),
        Route::Jev => response_from_jev_envelope(juror, envelope),
        Route::Chat => response_from_chat_envelope(juror, envelope),
        Route::Anthropic => response_from_anthropic_envelope(juror, envelope),
        Route::Gemini => response_from_gemini_envelope(juror, envelope),
        Route::Direct => response_from_direct_envelope(juror, envelope),
    }
}

/// Ingest every `.json` file directly inside `dir` in sorted
/// filename order, using each file stem as its juror label.
pub fn ingest_envelopes_dir(
    spec: &QuestionSpec,
    dir: &Path,
    route: Route,
) -> Result<IngestReport, Vec<String>> {
    let read_dir =
        std::fs::read_dir(dir).map_err(|_| vec!["directory cannot be read".to_string()])?;
    let mut files: Vec<(String, std::path::PathBuf)> = Vec::new();
    for entry in read_dir {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let raw_name = match path.file_name() {
            Some(n) => n,
            None => continue,
        };
        if !raw_name.as_encoded_bytes().ends_with(b".json") {
            continue;
        }
        let name = match raw_name.to_str() {
            Some(n) => n.to_string(),
            None => {
                return Err(vec!["an envelope filename is not valid UTF-8".to_string()]);
            }
        };
        files.push((name, path));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut responses: Vec<Response> = Vec::new();
    let mut seen_jurors: Vec<PText> = Vec::new();
    let mut failed_files: Vec<String> = Vec::new();
    let mut abstained = 0usize;

    for (file_name, path) in &files {
        let stem = file_name.strip_suffix(".json").unwrap_or(file_name);
        if stem.is_empty() {
            return Err(vec![format!("juror label for {} is empty", file_name)]);
        }
        let juror = PText::from_text(stem);
        if juror.holds_line_break() {
            return Err(vec![format!(
                "juror label for {} holds a newline",
                file_name
            )]);
        }
        if seen_jurors.contains(&juror) {
            return Err(vec![format!("duplicate juror {}", juror.display())]);
        }
        seen_jurors.push(juror.clone());

        let text = match read_text_or_defect(path) {
            Ok(text) => text,
            Err(_) => {
                failed_files.push(file_name.clone());
                continue;
            }
        };
        let envelope = match parse(&text) {
            Ok(value) => value,
            Err(_) => {
                failed_files.push(file_name.clone());
                continue;
            }
        };
        match read_with_route(&juror, &envelope, route) {
            Some(response) => {
                if response.abstained {
                    abstained += 1;
                }
                responses.push(response);
            }
            None => failed_files.push(file_name.clone()),
        }
    }

    let poll = Poll {
        question: spec.question.clone(),
        answers: spec.answers.clone(),
        responses,
    };
    let rendered = render_poll_json(&poll);
    let (_, round_trip_defects) = load_poll_text(&rendered);
    if !round_trip_defects.is_empty() {
        return Err(round_trip_defects);
    }

    let recorded = poll.responses.len();
    let failed = failed_files.len();
    Ok(IngestReport {
        poll,
        attempted: files.len(),
        recorded,
        failed,
        abstained,
        failed_files,
    })
}

/// Render a poll as canonical version 1 JSON ending with one
/// line feed.
pub fn render_poll_json(poll: &Poll) -> String {
    let mut text = dumps(&poll.to_json(), Some(2), false, false);
    text.push('\n');
    text
}
