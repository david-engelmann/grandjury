//! Ground-truth scoring for single models, pooled juries, and
//! cross-model accord juries.
//!
//! All existing descriptive readings remain neutral and take no
//! answer key. This module provides the explicit evaluation
//! surface that compares recorded juror polls against a stated
//! answer key and optional price table using exact rational
//! metrics and exact base ten decimal spend.

use std::path::Path;

use num_bigint::BigInt;
use num_rational::Ratio;

use crate::agreement::{jury_reading, poll_juries};
use crate::json::{dumps, parse, JsonValue};
use crate::polls::{
    fraction_text, percent, read_text_or_defect, reserve_coefficient_storage, share_json,
    working_precision, Poll, PriceTable, MAX_WORKING_PRECISION,
};
use crate::pydecimal::PyDecimal;
use crate::pynum::Num;
use crate::pytext::PText;
use crate::record::check_poll_text;

/// One ground truth answer key entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerKeyEntry {
    pub question: PText,
    pub expected: PText,
    pub category: Option<PText>,
}

/// Validated ground truth answer key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerKey {
    pub entries: Vec<AnswerKeyEntry>,
}

impl AnswerKey {
    pub fn find(&self, question: &PText) -> Option<&AnswerKeyEntry> {
        self.entries
            .iter()
            .find(|entry| &entry.question == question)
    }
}

fn check_key_text(
    entry: &JsonValue,
    index: usize,
    name: &str,
    defects: &mut Vec<String>,
    required: bool,
) -> Option<PText> {
    let value = match entry.get(name) {
        None => {
            if required {
                defects.push(format!("entry {} is missing field {}", index, name));
            }
            return None;
        }
        Some(value) => value,
    };
    let text = match value {
        JsonValue::Str(text) => text,
        _ => {
            defects.push(format!("entry {} field {} has the wrong type", index, name));
            return None;
        }
    };
    if text.is_empty() {
        defects.push(format!("entry {} field {} is empty", index, name));
        return None;
    }
    if text.holds_unpaired_surrogate() {
        defects.push(format!(
            "entry {} field {} holds an unpaired surrogate",
            index, name
        ));
        return None;
    }
    if text.holds_line_break() {
        defects.push(format!("entry {} field {} holds a newline", index, name));
        return None;
    }
    Some(text.clone())
}

/// Parse answer key JSON text, naming every reachable defect.
pub fn load_answer_key_text(text: &str) -> (Option<AnswerKey>, Vec<String>) {
    let data = match parse(text) {
        Ok(data) => data,
        Err(_) => return (None, vec!["input is not valid JSON".to_string()]),
    };
    if data.as_object().is_none() {
        return (None, vec!["input is not a JSON object".to_string()]);
    }
    let mut defects: Vec<String> = Vec::new();
    let mut entries: Vec<AnswerKeyEntry> = Vec::new();
    let mut seen_questions: Vec<PText> = Vec::new();
    match data.get("entries") {
        None => defects.push("missing field entries".to_string()),
        Some(JsonValue::Arr(items)) => {
            if items.is_empty() {
                defects.push("field entries is empty".to_string());
            }
            for (index, item) in items.iter().enumerate() {
                if item.as_object().is_none() {
                    defects.push(format!("entry {} is not an object", index));
                    continue;
                }
                let before = defects.len();
                let question = check_key_text(item, index, "question", &mut defects, true);
                let expected = check_key_text(item, index, "expected", &mut defects, true);
                let category = check_key_text(item, index, "category", &mut defects, false);
                if let Some(ref q) = question {
                    if seen_questions.contains(q) {
                        defects.push(format!("duplicate question {}", q.display()));
                        continue;
                    }
                    seen_questions.push(q.clone());
                }
                if defects.len() == before {
                    entries.push(AnswerKeyEntry {
                        question: question.expect("clean question"),
                        expected: expected.expect("clean expected"),
                        category,
                    });
                }
            }
        }
        Some(_) => defects.push("field entries has the wrong type".to_string()),
    }
    if !defects.is_empty() {
        return (None, defects);
    }
    (Some(AnswerKey { entries }), Vec::new())
}

/// Read an answer key file from disk under the GJ-49 UTF-8 and
/// read failure parting.
pub fn load_answer_key_file(path: &Path) -> (Option<AnswerKey>, Vec<String>) {
    let text = match read_text_or_defect(path) {
        Ok(text) => text,
        Err(defect) => return (None, vec![defect]),
    };
    load_answer_key_text(&text)
}

/// Exact rational accuracy and error metrics over a subset of
/// questions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BucketMetrics {
    pub label: String,
    pub questions: usize,
    pub answered: usize,
    pub correct: usize,
    pub wrong: usize,
    pub abstained_or_tied: usize,
    pub accuracy: Ratio<BigInt>,
    pub coverage: Ratio<BigInt>,
    pub error_rate: Ratio<BigInt>,
    pub answered_error_rate: Ratio<BigInt>,
}

impl BucketMetrics {
    fn from_counts(label: String, questions: usize, correct: usize, wrong: usize) -> BucketMetrics {
        let answered = correct + wrong;
        let abstained_or_tied = questions.saturating_sub(answered);
        let ratio = |num: usize, den: usize| {
            if den == 0 {
                Ratio::from(BigInt::from(0))
            } else {
                Ratio::new(BigInt::from(num), BigInt::from(den))
            }
        };
        BucketMetrics {
            label,
            questions,
            answered,
            correct,
            wrong,
            abstained_or_tied,
            accuracy: ratio(correct, answered),
            coverage: ratio(answered, questions),
            error_rate: ratio(wrong, questions),
            answered_error_rate: ratio(wrong, answered),
        }
    }
}

/// Exact spend summary attached to a scorecard when a price
/// table is provided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendSummary {
    pub priced_responses: usize,
    pub unpriced_responses: usize,
    pub total_dollars: String,
    pub cost_per_correct: Option<String>,
}

/// Full scorecard for one model, the pooled jury, or the
/// cross-model accord jury.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scorecard {
    pub name: String,
    pub overall: BucketMetrics,
    pub categories: Vec<BucketMetrics>,
    pub spend: Option<SpendSummary>,
}

/// Complete ground truth evaluation report across one or more
/// polls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreReport {
    pub questions: usize,
    pub ballots: usize,
    pub valid_ballots: usize,
    pub abstained_ballots: usize,
    pub spoiled_ballots: usize,
    pub models: Vec<Scorecard>,
    pub pooled: Scorecard,
    pub accord: Scorecard,
    pub best_single_model: Option<String>,
}

fn decimal_ratio_six(total: &PyDecimal, count: usize) -> Option<String> {
    if count == 0 {
        return None;
    }
    let ratio = total.to_fraction() / Ratio::from(BigInt::from(count));
    let scale = BigInt::from(1_000_000u64);
    let scaled = ratio * Ratio::from(scale);
    let numer = scaled.numer().clone();
    let denom = scaled.denom().clone();
    let half_up = (&numer * BigInt::from(2) + &denom) / (&denom * BigInt::from(2));
    let million = BigInt::from(1_000_000u64);
    let whole = &half_up / &million;
    let frac = &half_up % &million;
    Some(format!("{}.{:06}", whole, frac))
}

fn compute_spend(
    responses_priced: &[PyDecimal],
    unpriced_responses: usize,
    correct: usize,
) -> Result<SpendSummary, String> {
    let precision = if responses_priced.is_empty() {
        28
    } else {
        working_precision(responses_priced)
    };
    if precision > MAX_WORKING_PRECISION {
        return Err("price precision exceeds working limit".to_string());
    }
    let _storage = reserve_coefficient_storage(precision)
        .ok_or_else(|| "price precision exceeds working limit".to_string())?;
    let mut total = PyDecimal::zero();
    for price in responses_priced {
        total = total.added_exact(price);
    }
    let ratio_six = decimal_ratio_six(&total, 1).unwrap_or_else(|| "0.000000".to_string());
    let cost_per_correct = decimal_ratio_six(&total, correct);
    Ok(SpendSummary {
        priced_responses: responses_priced.len(),
        unpriced_responses,
        total_dollars: ratio_six,
        cost_per_correct,
    })
}

#[derive(Default)]
struct RunningCounts {
    questions: usize,
    correct: usize,
    wrong: usize,
}

impl RunningCounts {
    fn record(&mut self, decision: Option<&PText>, expected: &PText) {
        self.questions += 1;
        if let Some(chosen) = decision {
            if chosen == expected {
                self.correct += 1;
            } else {
                self.wrong += 1;
            }
        }
    }
}

fn build_scorecard(
    name: String,
    overall: &RunningCounts,
    category_order: &[PText],
    categories: &[RunningCounts],
    spend: Option<SpendSummary>,
) -> Scorecard {
    let overall_metrics = BucketMetrics::from_counts(
        "overall".to_string(),
        overall.questions,
        overall.correct,
        overall.wrong,
    );
    let cat_metrics = category_order
        .iter()
        .zip(categories.iter())
        .filter(|(_, c)| c.questions > 0)
        .map(|(cat, c)| BucketMetrics::from_counts(cat.display(), c.questions, c.correct, c.wrong))
        .collect();
    Scorecard {
        name,
        overall: overall_metrics,
        categories: cat_metrics,
        spend,
    }
}

/// Score a list of polls against an explicit `AnswerKey` and
/// optional `PriceTable`.
pub fn score_polls(
    polls: &[Poll],
    key: &AnswerKey,
    prices: Option<&PriceTable>,
) -> Result<ScoreReport, String> {
    check_poll_text(polls)?;
    let mut seen_questions: Vec<&PText> = Vec::new();
    for poll in polls {
        if seen_questions.contains(&&poll.question) {
            return Err(format!("duplicate question {}", poll.question.display()));
        }
        if key.find(&poll.question).is_none() {
            return Err(format!(
                "question not in answer key {}",
                poll.question.display()
            ));
        }
        seen_questions.push(&poll.question);
    }

    let mut category_order: Vec<PText> = Vec::new();
    for entry in &key.entries {
        if let Some(cat) = &entry.category {
            if !category_order.contains(cat) {
                category_order.push(cat.clone());
            }
        }
    }

    let mut model_order: Vec<PText> = Vec::new();
    for poll in polls {
        for response in &poll.responses {
            if !model_order.contains(&response.model) {
                model_order.push(response.model.clone());
            }
        }
    }

    let mut ballots = 0usize;
    let mut valid_ballots = 0usize;
    let mut abstained_ballots = 0usize;
    let mut spoiled_ballots = 0usize;

    let mut model_overall: Vec<RunningCounts> = (0..model_order.len())
        .map(|_| RunningCounts::default())
        .collect();
    let mut model_cats: Vec<Vec<RunningCounts>> = (0..model_order.len())
        .map(|_| {
            (0..category_order.len())
                .map(|_| RunningCounts::default())
                .collect()
        })
        .collect();
    let mut model_prices: Vec<Vec<PyDecimal>> = vec![Vec::new(); model_order.len()];
    let mut model_unpriced: Vec<usize> = vec![0; model_order.len()];

    let mut pooled_overall = RunningCounts::default();
    let mut pooled_cats: Vec<RunningCounts> = (0..category_order.len())
        .map(|_| RunningCounts::default())
        .collect();

    let mut accord_overall = RunningCounts::default();
    let mut accord_cats: Vec<RunningCounts> = (0..category_order.len())
        .map(|_| RunningCounts::default())
        .collect();

    let mut all_prices: Vec<PyDecimal> = Vec::new();
    let mut all_unpriced = 0usize;

    for poll in polls {
        let entry = key.find(&poll.question).expect("checked question in key");
        let cat_slot = entry
            .category
            .as_ref()
            .and_then(|c| category_order.iter().position(|held| held == c));

        let refs: Vec<_> = poll.responses.iter().collect();
        let pooled_reading = jury_reading(poll, &refs);
        ballots += pooled_reading.recorded;
        valid_ballots += pooled_reading.valid;
        abstained_ballots += pooled_reading.abstained;
        spoiled_ballots += pooled_reading.spoiled;

        pooled_overall.record(pooled_reading.plurality.as_ref(), &entry.expected);
        if let Some(slot) = cat_slot {
            pooled_cats[slot].record(pooled_reading.plurality.as_ref(), &entry.expected);
        }

        if let Some(table) = prices {
            for response in &poll.responses {
                match table.get(&response.model) {
                    Some(price) => all_prices.push(price.clone()),
                    None => all_unpriced += 1,
                }
            }
        }

        let juries = poll_juries(poll);
        let mut standing_pluralities: Vec<PText> = Vec::new();
        for (model_idx, model) in model_order.iter().enumerate() {
            let responses = juries
                .iter()
                .find(|(m, _)| m == model)
                .map(|(_, r)| r.as_slice())
                .unwrap_or(&[]);
            let reading = jury_reading(poll, responses);
            if let Some(table) = prices {
                for response in responses {
                    match table.get(&response.model) {
                        Some(price) => model_prices[model_idx].push(price.clone()),
                        None => model_unpriced[model_idx] += 1,
                    }
                }
            }
            if let Some(ref winner) = reading.plurality {
                standing_pluralities.push(winner.clone());
            }
            model_overall[model_idx].record(reading.plurality.as_ref(), &entry.expected);
            if let Some(slot) = cat_slot {
                model_cats[model_idx][slot].record(reading.plurality.as_ref(), &entry.expected);
            }
        }

        let accord_decision = if standing_pluralities.len() >= 2
            && standing_pluralities
                .iter()
                .all(|choice| choice == &standing_pluralities[0])
        {
            Some(&standing_pluralities[0])
        } else {
            None
        };
        accord_overall.record(accord_decision, &entry.expected);
        if let Some(slot) = cat_slot {
            accord_cats[slot].record(accord_decision, &entry.expected);
        }
    }

    let mut models: Vec<Scorecard> = Vec::with_capacity(model_order.len());
    for (i, model) in model_order.iter().enumerate() {
        let spend = match prices {
            Some(_) => Some(compute_spend(
                &model_prices[i],
                model_unpriced[i],
                model_overall[i].correct,
            )?),
            None => None,
        };
        models.push(build_scorecard(
            model.display(),
            &model_overall[i],
            &category_order,
            &model_cats[i],
            spend,
        ));
    }

    let pooled_spend = match prices {
        Some(_) => Some(compute_spend(
            &all_prices,
            all_unpriced,
            pooled_overall.correct,
        )?),
        None => None,
    };
    let accord_spend = match prices {
        Some(_) => Some(compute_spend(
            &all_prices,
            all_unpriced,
            accord_overall.correct,
        )?),
        None => None,
    };

    let pooled = build_scorecard(
        "pooled jury".to_string(),
        &pooled_overall,
        &category_order,
        &pooled_cats,
        pooled_spend,
    );
    let accord = build_scorecard(
        "accord jury".to_string(),
        &accord_overall,
        &category_order,
        &accord_cats,
        accord_spend,
    );

    let best_single_model = models
        .iter()
        .min_by(|a, b| {
            a.overall
                .wrong
                .cmp(&b.overall.wrong)
                .then_with(|| b.overall.correct.cmp(&a.overall.correct))
        })
        .map(|card| card.name.clone());

    Ok(ScoreReport {
        questions: polls.len(),
        ballots,
        valid_ballots,
        abstained_ballots,
        spoiled_ballots,
        models,
        pooled,
        accord,
        best_single_model,
    })
}

fn push_scorecard_lines(card: &Scorecard, kind: &str, lines: &mut Vec<String>) {
    lines.push(format!("{}, {}", kind, card.name));
    lines.push(format!(
        "  overall, questions {}, answered {}, correct {}, wrong {}, abstained {}, accuracy {}, {}%, coverage {}, {}%, error {}, {}%, answered error {}, {}%",
        card.overall.questions,
        card.overall.answered,
        card.overall.correct,
        card.overall.wrong,
        card.overall.abstained_or_tied,
        fraction_text(&card.overall.accuracy),
        percent(&card.overall.accuracy),
        fraction_text(&card.overall.coverage),
        percent(&card.overall.coverage),
        fraction_text(&card.overall.error_rate),
        percent(&card.overall.error_rate),
        fraction_text(&card.overall.answered_error_rate),
        percent(&card.overall.answered_error_rate),
    ));
    for cat in &card.categories {
        lines.push(format!(
            "  category {}, questions {}, answered {}, correct {}, wrong {}, abstained {}, accuracy {}, {}%, coverage {}, {}%, error {}, {}%, answered error {}, {}%",
            cat.label,
            cat.questions,
            cat.answered,
            cat.correct,
            cat.wrong,
            cat.abstained_or_tied,
            fraction_text(&cat.accuracy),
            percent(&cat.accuracy),
            fraction_text(&cat.coverage),
            percent(&cat.coverage),
            fraction_text(&cat.error_rate),
            percent(&cat.error_rate),
            fraction_text(&cat.answered_error_rate),
            percent(&cat.answered_error_rate),
        ));
    }
    if let Some(spend) = &card.spend {
        let cpc = spend.cost_per_correct.as_deref().unwrap_or("not counted");
        lines.push(format!(
            "  spend, priced {}, unpriced {}, total {} dollars, cost per correct {}",
            spend.priced_responses, spend.unpriced_responses, spend.total_dollars, cpc
        ));
    }
}

/// Render a `ScoreReport` as deterministic plain text lines.
pub fn render_score_lines(report: &ScoreReport) -> Vec<String> {
    let mut lines = vec![
        format!("questions, {}", report.questions),
        format!(
            "ballots, recorded {}, valid {}, abstained {}, spoiled {}",
            report.ballots, report.valid_ballots, report.abstained_ballots, report.spoiled_ballots
        ),
    ];
    for model in &report.models {
        push_scorecard_lines(model, "model", &mut lines);
    }
    push_scorecard_lines(&report.pooled, "jury", &mut lines);
    push_scorecard_lines(&report.accord, "jury", &mut lines);
    if let Some(ref best_name) = report.best_single_model {
        if let Some(best) = report.models.iter().find(|m| &m.name == best_name) {
            let pooled_delta = best.overall.wrong as isize - report.pooled.overall.wrong as isize;
            let accord_delta = best.overall.wrong as isize - report.accord.overall.wrong as isize;
            lines.push(format!(
                "comparison, best single {}, wrong {}, pooled fewer wrong {}, accord fewer wrong {}",
                best_name, best.overall.wrong, pooled_delta, accord_delta
            ));
        }
    }
    lines
}

fn bucket_json(b: &BucketMetrics) -> JsonValue {
    JsonValue::object(vec![
        (
            PText::from_text("label"),
            JsonValue::Str(PText::from_text(&b.label)),
        ),
        (
            PText::from_text("questions"),
            JsonValue::Num(Num::Int(BigInt::from(b.questions))),
        ),
        (
            PText::from_text("answered"),
            JsonValue::Num(Num::Int(BigInt::from(b.answered))),
        ),
        (
            PText::from_text("correct"),
            JsonValue::Num(Num::Int(BigInt::from(b.correct))),
        ),
        (
            PText::from_text("wrong"),
            JsonValue::Num(Num::Int(BigInt::from(b.wrong))),
        ),
        (
            PText::from_text("abstained_or_tied"),
            JsonValue::Num(Num::Int(BigInt::from(b.abstained_or_tied))),
        ),
        (PText::from_text("accuracy"), share_json(&b.accuracy)),
        (PText::from_text("coverage"), share_json(&b.coverage)),
        (PText::from_text("error_rate"), share_json(&b.error_rate)),
        (
            PText::from_text("answered_error_rate"),
            share_json(&b.answered_error_rate),
        ),
    ])
}

fn scorecard_json(card: &Scorecard) -> JsonValue {
    let spend_val = match &card.spend {
        Some(s) => JsonValue::object(vec![
            (
                PText::from_text("priced_responses"),
                JsonValue::Num(Num::Int(BigInt::from(s.priced_responses))),
            ),
            (
                PText::from_text("unpriced_responses"),
                JsonValue::Num(Num::Int(BigInt::from(s.unpriced_responses))),
            ),
            (
                PText::from_text("total_dollars"),
                JsonValue::Str(PText::from_text(&s.total_dollars)),
            ),
            (
                PText::from_text("cost_per_correct"),
                match &s.cost_per_correct {
                    Some(c) => JsonValue::Str(PText::from_text(c)),
                    None => JsonValue::Null,
                },
            ),
        ]),
        None => JsonValue::Null,
    };
    JsonValue::object(vec![
        (
            PText::from_text("name"),
            JsonValue::Str(PText::from_text(&card.name)),
        ),
        (PText::from_text("overall"), bucket_json(&card.overall)),
        (
            PText::from_text("categories"),
            JsonValue::Arr(card.categories.iter().map(bucket_json).collect()),
        ),
        (PText::from_text("spend"), spend_val),
    ])
}

/// Render a `ScoreReport` as deterministic JSON.
pub fn render_score_json(report: &ScoreReport) -> String {
    let val = JsonValue::object(vec![
        (
            PText::from_text("questions"),
            JsonValue::Num(Num::Int(BigInt::from(report.questions))),
        ),
        (
            PText::from_text("ballots"),
            JsonValue::Num(Num::Int(BigInt::from(report.ballots))),
        ),
        (
            PText::from_text("valid_ballots"),
            JsonValue::Num(Num::Int(BigInt::from(report.valid_ballots))),
        ),
        (
            PText::from_text("abstained_ballots"),
            JsonValue::Num(Num::Int(BigInt::from(report.abstained_ballots))),
        ),
        (
            PText::from_text("spoiled_ballots"),
            JsonValue::Num(Num::Int(BigInt::from(report.spoiled_ballots))),
        ),
        (
            PText::from_text("models"),
            JsonValue::Arr(report.models.iter().map(scorecard_json).collect()),
        ),
        (PText::from_text("pooled"), scorecard_json(&report.pooled)),
        (PText::from_text("accord"), scorecard_json(&report.accord)),
        (
            PText::from_text("best_single_model"),
            match &report.best_single_model {
                Some(name) => JsonValue::Str(PText::from_text(name)),
                None => JsonValue::Null,
            },
        ),
    ]);
    dumps(&val, Some(2), true, false)
}
