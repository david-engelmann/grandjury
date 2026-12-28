//! grandjury, poll tiny models and render the stadium vote.
//!
//! The library carries the whole surface. The poll loader
//! reads a recorded poll under the defect rules of GJ-1 and
//! GJ-2 and never raises. The tally and the stadium view
//! render a loaded poll under GJ-3, the tally holding exact
//! fractions of the valid responses. The cost report renders
//! a poll priced by a table of decimal strings under GJ-4, at
//! totals of six decimals with halves rounded up. The seats
//! module reads one recorded answer envelope of each route as
//! a poll response under GJ-5. The agreement reading compares
//! the juries of several polls by the model that produced each
//! response, under GJ-8. The wave comparison reading pairs two
//! recorded waves and states the movement of each jury
//! plurality between them, under GJ-10. The census reading
//! reads across the recorded poll sets and states the
//! plurality of each jury at each asking of each question and
//! the totals of the whole record, under GJ-11. The juror
//! ledger reading reads the whole record respondent by
//! respondent and states the counts of each respondent, the
//! movement of its own answers, and how often its answer
//! stood with the plurality of its jury, under GJ-13. The
//! dissent reading reads the whole record asking by
//! asking and states the plurality of each jury, the
//! margin it stood by, and the respondents who stood
//! against it, under GJ-15. The bench reading reads the
//! whole record model by model and states the plurality
//! of each model at each asking pooled over the juror
//! names it answered under, the count of its valid
//! answers, and how many of them stood with the pooled
//! plurality of the asking, under GJ-23. The swing reading reads the
//! whole record question by question and states the
//! plurality of each asking pooled over the valid
//! responses of the whole poll, the margin it stood by,
//! and the course of each question across its askings,
//! under GJ-17. The minority reading reads the whole
//! record question by question and states the plurality
//! of each asking pooled over the whole poll, the margin
//! it stood by, and the respondents whose valid answer
//! was not the pooled plurality answer, under GJ-19. The
//! pool reading reads the whole record question by
//! question and states the pooled counts of each asking,
//! the count and the share of every offered answer among
//! its pooled valid responses, and its pooled plurality,
//! under GJ-25. The aggregate reading reads the whole
//! record question by question and states for each
//! question the counts of all its askings summed as one
//! pool, the count and the share of every offered answer
//! of the question among its pooled valid responses, and
//! the pooled plurality of the question, under GJ-27. The
//! canvass reading reads the whole record question by
//! question and states for each question, per jury, the
//! counts of the jury summed over the askings of the
//! question, the count and the share of every offered
//! answer of the question among the summed valid responses
//! of the jury, and the plurality of the jury at the
//! question, under GJ-29. The roll reading reads the
//! whole record jury by jury and states for each jury
//! the block of the jury at every question it stands at,
//! the counts of the jury summed over the askings of the
//! question, the count and the share of every offered
//! answer of the question among the summed valid responses
//! of the jury, and the plurality of the jury at the
//! question, with the standing of the jury over the
//! record closing its section, under GJ-31. The
//! muster reading reads the whole record question by
//! question and states for each question, under each
//! offered answer of the question, the row of that
//! answer in the block of every jury of the question,
//! the count of the valid responses of the question
//! that chose the answer, the count of the juries whose
//! summed count of the answer stands at one or more,
//! and the count of the juries whose block plurality
//! the answer is, under GJ-33. The margin reading
//! reads the whole record question by question and
//! states for each question the margin by which the
//! pooled plurality of the question stands and the
//! margin by which the summed plurality of each jury
//! at the question stands, under GJ-35. The accord reading
//! reads the whole record question by question and
//! states for each question the standing of each set
//! that asked it, the counts and the pooled plurality
//! and the margin of that set at the question, and
//! whether the sets that hold a plurality at the
//! question name one answer, under GJ-37. The standing reading
//! reads the whole record set by set and states for each set
//! the standing of the set over the whole record, the questions
//! it asked and at how many of them it held a plurality and at
//! how many its top counts tied and at how many it held no
//! valid response and at how many its plurality was the accord
//! of the question and at how many it was the pooled plurality
//! of the question, under GJ-39. The answers reading
//! reads the whole record answer by answer and states
//! for each answer every question at which it was
//! offered, the count of the parts holding it at that
//! question, and at how many of those questions the
//! accord of the question names it and at how many
//! the pooled plurality of the question names it,
//! under GJ-41. The pairing reading
//! reads the whole record set pair by set pair and
//! states for each pair of sets every question the
//! pair shares, the part of each set at the question
//! in the form of the accord, the pairing of the pair
//! at the question, and the standing of the pair over
//! the record, under GJ-43. The shares reading
//! reads the whole record set by set and
//! states for each set every question it asks and
//! the share of the question's valid responses the
//! set holds at it as an exact fraction, and the
//! standing of the set over the record, under GJ-47. The
//! launch modules ingest, gate, and score add multi-route
//! envelope normalization, deterministic exact-rational
//! policy gating, and ground-truth evaluation. The forms
//! the readings across the recorded sets share live in
//! record. The command line surface lives in cli, the
//! ported maintainer makers live in makers, and the
//! codepoint scan lives in scan.
//!
//! ```
//! use grandjury::gate::{evaluate_gate, parse_exact_share, GatePolicy};
//! use grandjury::polls::{render_tally_lines, Poll, Response};
//!
//! let poll = Poll::new(
//!     "Is this release advisory authentic?",
//!     &["authentic", "forged"],
//!     vec![
//!         Response::new("alpha-1", "alpha", "forged", "checksum mismatch"),
//!         Response::new("beta-1", "beta", "forged", "signature invalid"),
//!         Response::abstained("gamma-1", "gamma", "authentic", "low confidence"),
//!     ],
//! );
//! let tally = render_tally_lines(&poll).expect("valid poll");
//! assert!(tally.iter().any(|line| line == "forged, 2, 100.0%"));
//! assert!(tally.iter().any(|line| line == "abstained, 1"));
//!
//! let policy = GatePolicy {
//!     min_valid: Some(2),
//!     min_share: parse_exact_share("3/4"),
//!     require_accord: true,
//!     ..GatePolicy::default()
//! };
//! let verdict = evaluate_gate(&poll, &policy).expect("gate evaluates");
//! assert!(verdict.passed);
//! assert_eq!(verdict.plurality.as_deref(), Some("forged"));
//! ```

pub mod accord;
pub mod aggregate;
pub mod agreement;
pub mod answers;
pub mod bench;
pub mod canvass;
pub mod census;
pub mod cli;
pub mod compare;
pub mod dissent;
pub mod gate;
pub mod ingest;
pub mod json;
pub mod ledger;
pub mod makers;
pub mod margin;
pub mod minority;
pub mod muster;
pub mod pairs;
pub mod polls;
pub mod pool;
pub mod pydecimal;
pub mod pynum;
pub mod pytext;
pub mod pyunicode;
pub mod record;
pub mod roll;
pub mod scan;
pub mod score;
pub mod seats;
pub mod shares;
pub mod standing;
pub mod swing;
