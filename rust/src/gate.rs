//! Deterministic exact-rational policy gating over a poll.
//!
//! Evaluates a valid poll against explicit thresholds for valid
//! vote count, plurality margin, top answer share, abstained
//! count, spoiled count, standing plurality, and cross-model
//! accord. Every violated rule is collected in one pass.

use num_bigint::BigInt;
use num_rational::Ratio;
use num_traits::{Signed, Zero};

use crate::agreement::{jury_reading, poll_juries};
use crate::json::{dumps, JsonValue};
use crate::polls::{fraction_text, percent, tally_poll, Poll};
use crate::pytext::PText;
use crate::record::check_poll_text;

/// Policy thresholds evaluated by `evaluate_gate`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GatePolicy {
    pub min_valid: Option<usize>,
    pub min_margin: Option<usize>,
    pub min_share: Option<Ratio<BigInt>>,
    pub max_abstained: Option<usize>,
    pub max_spoiled: Option<usize>,
    pub require_plurality: bool,
    pub require_accord: bool,
}

/// Outcome of evaluating one poll against a `GatePolicy`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateReport {
    pub question: String,
    pub passed: bool,
    pub recorded: usize,
    pub valid: usize,
    pub abstained: usize,
    pub spoiled: usize,
    pub plurality: Option<String>,
    pub top_count: usize,
    pub margin: Option<usize>,
    pub top_share: Option<Ratio<BigInt>>,
    pub juries_total: usize,
    pub juries_with_plurality: usize,
    pub accord: bool,
    pub failures: Vec<String>,
}

/// Parse an exact share threshold in the closed interval
/// `[0, 1]` from either a fraction `P/Q` or a decimal string
/// such as `0.75`, `0`, or `1`. Never uses binary floats.
pub fn parse_exact_share(text: &str) -> Option<Ratio<BigInt>> {
    if text.is_empty() || text.trim() != text {
        return None;
    }
    let ratio = if let Some((num_s, den_s)) = text.split_once('/') {
        if num_s.is_empty()
            || den_s.is_empty()
            || !num_s.bytes().all(|b| b.is_ascii_digit())
            || !den_s.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let num = num_s.parse::<BigInt>().ok()?;
        let den = den_s.parse::<BigInt>().ok()?;
        if den.is_zero() {
            return None;
        }
        Ratio::new(num, den)
    } else if let Some((whole, frac)) = text.split_once('.') {
        if (whole.is_empty() && frac.is_empty())
            || !whole.bytes().all(|b| b.is_ascii_digit())
            || !frac.bytes().all(|b| b.is_ascii_digit())
            || frac.is_empty()
        {
            return None;
        }
        let digits = format!("{}{}", whole, frac);
        let num = digits.parse::<BigInt>().ok()?;
        let den = BigInt::from(10u8).pow(u32::try_from(frac.len()).ok()?);
        Ratio::new(num, den)
    } else {
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let num = text.parse::<BigInt>().ok()?;
        Ratio::from(num)
    };
    let one = Ratio::from(BigInt::from(1));
    if ratio.is_negative() || ratio > one {
        return None;
    }
    Some(ratio)
}

/// Evaluate one valid poll against `policy`, accumulating every
/// violated rule in order.
pub fn evaluate_gate(poll: &Poll, policy: &GatePolicy) -> Result<GateReport, String> {
    check_poll_text(std::slice::from_ref(poll))?;
    let tally = tally_poll(poll);
    let refs: Vec<_> = poll.responses.iter().collect();
    let pooled = jury_reading(poll, &refs);
    let margin = pooled.margin();
    let top_count = pooled
        .rows
        .iter()
        .map(|(_, count, _)| *count)
        .max()
        .unwrap_or(0);
    let top_share = pooled.plurality.as_ref().and_then(|winner| {
        pooled
            .rows
            .iter()
            .find(|(answer, _, _)| answer == winner)
            .map(|(_, _, share)| share.clone())
    });

    let juries = poll_juries(poll);
    let mut standing: Vec<PText> = Vec::new();
    for (_, responses) in &juries {
        let reading = jury_reading(poll, responses);
        if let Some(winner) = reading.plurality {
            standing.push(winner);
        }
    }
    let juries_with_plurality = standing.len();
    let accord = juries_with_plurality >= 2 && standing.iter().all(|answer| answer == &standing[0]);

    let mut failures: Vec<String> = Vec::new();
    if let Some(min_valid) = policy.min_valid {
        if tally.valid < min_valid {
            failures.push(format!(
                "valid {} is below min-valid {}",
                tally.valid, min_valid
            ));
        }
    }
    if let Some(max_abstained) = policy.max_abstained {
        if tally.abstained > max_abstained {
            failures.push(format!(
                "abstained {} exceeds max-abstained {}",
                tally.abstained, max_abstained
            ));
        }
    }
    if let Some(max_spoiled) = policy.max_spoiled {
        if tally.spoiled > max_spoiled {
            failures.push(format!(
                "spoiled {} exceeds max-spoiled {}",
                tally.spoiled, max_spoiled
            ));
        }
    }
    if policy.require_plurality && pooled.plurality.is_none() {
        failures.push("no standing plurality".to_string());
    }
    if let Some(min_margin) = policy.min_margin {
        match margin {
            Some(found) if found >= min_margin => {}
            Some(found) => {
                failures.push(format!(
                    "margin {} is below min-margin {}",
                    found, min_margin
                ));
            }
            None => {
                failures.push(format!(
                    "margin not counted is below min-margin {}",
                    min_margin
                ));
            }
        }
    }
    if let Some(min_share) = &policy.min_share {
        match &top_share {
            Some(found) if found >= min_share => {}
            Some(found) => failures.push(format!(
                "top share {} is below min-share {}",
                fraction_text(found),
                fraction_text(min_share)
            )),
            None => failures.push(format!(
                "top share not counted is below min-share {}",
                fraction_text(min_share)
            )),
        }
    }
    if policy.require_accord && !accord {
        failures.push(format!(
            "cross-model accord not met ({} of {} juries hold a plurality)",
            juries_with_plurality,
            juries.len()
        ));
    }

    Ok(GateReport {
        question: poll.question.display(),
        passed: failures.is_empty(),
        recorded: tally.responses,
        valid: tally.valid,
        abstained: tally.abstained,
        spoiled: tally.spoiled,
        plurality: pooled.plurality.map(|a| a.display()),
        top_count,
        margin,
        top_share,
        juries_total: juries.len(),
        juries_with_plurality,
        accord,
        failures,
    })
}

/// Render a `GateReport` in grandjury's deterministic plain
/// text line format.
pub fn render_gate_lines(report: &GateReport) -> Vec<String> {
    let mut lines = vec![
        format!("question, {}", report.question),
        format!(
            "counts, recorded {}, valid {}, abstained {}, spoiled {}",
            report.recorded, report.valid, report.abstained, report.spoiled
        ),
        format!(
            "plurality, {}",
            report.plurality.as_deref().unwrap_or("none")
        ),
        format!(
            "margin, {}",
            match report.margin {
                Some(m) => m.to_string(),
                None => "not counted".to_string(),
            }
        ),
        format!(
            "top share, {}",
            match &report.top_share {
                Some(s) => format!("{}, {}%", fraction_text(s), percent(s)),
                None => "not counted".to_string(),
            }
        ),
        format!(
            "accord, {}, {} of {} juries",
            if report.accord { "yes" } else { "no" },
            report.juries_with_plurality,
            report.juries_total
        ),
        format!("gate, {}", if report.passed { "pass" } else { "fail" }),
    ];
    for failure in &report.failures {
        lines.push(format!("failure, {}", failure));
    }
    lines
}

/// Render a `GateReport` as deterministic JSON.
pub fn render_gate_json(report: &GateReport) -> String {
    let share_val = match &report.top_share {
        Some(share) => JsonValue::object(vec![
            (
                PText::from_text("exact"),
                JsonValue::Str(PText::from_text(&fraction_text(share))),
            ),
            (
                PText::from_text("numerator"),
                JsonValue::Num(crate::pynum::Num::Int(share.numer().clone())),
            ),
            (
                PText::from_text("denominator"),
                JsonValue::Num(crate::pynum::Num::Int(share.denom().clone())),
            ),
            (
                PText::from_text("percent"),
                JsonValue::Str(PText::from_text(&format!("{}%", percent(share)))),
            ),
        ]),
        None => JsonValue::Null,
    };
    let val = JsonValue::object(vec![
        (
            PText::from_text("question"),
            JsonValue::Str(PText::from_text(&report.question)),
        ),
        (PText::from_text("passed"), JsonValue::Bool(report.passed)),
        (
            PText::from_text("recorded"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(report.recorded))),
        ),
        (
            PText::from_text("valid"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(report.valid))),
        ),
        (
            PText::from_text("abstained"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(report.abstained))),
        ),
        (
            PText::from_text("spoiled"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(report.spoiled))),
        ),
        (
            PText::from_text("plurality"),
            match &report.plurality {
                Some(p) => JsonValue::Str(PText::from_text(p)),
                None => JsonValue::Null,
            },
        ),
        (
            PText::from_text("top_count"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(report.top_count))),
        ),
        (
            PText::from_text("margin"),
            match report.margin {
                Some(m) => JsonValue::Num(crate::pynum::Num::Int(BigInt::from(m))),
                None => JsonValue::Null,
            },
        ),
        (PText::from_text("top_share"), share_val),
        (
            PText::from_text("juries_total"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(report.juries_total))),
        ),
        (
            PText::from_text("juries_with_plurality"),
            JsonValue::Num(crate::pynum::Num::Int(BigInt::from(
                report.juries_with_plurality,
            ))),
        ),
        (PText::from_text("accord"), JsonValue::Bool(report.accord)),
        (
            PText::from_text("failures"),
            JsonValue::Arr(
                report
                    .failures
                    .iter()
                    .map(|f| JsonValue::Str(PText::from_text(f)))
                    .collect(),
            ),
        ),
    ]);
    dumps(&val, Some(2), true, false)
}
