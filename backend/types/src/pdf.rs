use std::{collections::HashMap, fmt::Display};

use crate::{
    colors::HexColor,
    difficulty::{AbsoluteDifficulty, DifficultyCategory, RelativeDifficulty},
    lang::Language,
};
use serde::{Deserialize, Deserializer, Serialize};

// QuestionSetFormattingOptions::default()
const DEFAULT_QUESTION_COLUMNS: u8 = 2;
const DEFAULT_HEADING: Option<SanitizedTypstString> = None;
const DEFAULT_PROBLEM_SPACING: Option<u16> = None;
const DEFAULT_PAGEBREAK_AFTER: bool = false;

// DocumentOptions::default()
const DEFAULT_TITLE: Option<SanitizedTypstString> = None;
const DEFAULT_SUBTITLE: Option<SanitizedTypstString> = None;
const DEFAULT_NAME_FIELD: bool = false;
const DEFAULT_ANSWER_COLUMNS: u8 = 3;
const DEFAULT_FONT_SIZE: u8 = 10;
const DEFAULT_X_MARGIN: u8 = 20;
const DEFAULT_Y_MARGIN: u8 = 20;
const DEFAULT_LANG: Language = Language::Sv;
const DEFAULT_MAX_PREFIX_GROUP: u8 = 3;
const DEFAULT_PAPER_SIZE: PaperSize = PaperSize::A4;
const DEFAULT_SHOW_SOLUTIONS: ShowSolutions = ShowSolutions::First;
const DEFAULT_PAR_SPACING: Option<u8> = None;
const DEFAULT_COLORS: bool = true;
const DEFAULT_PAGE_BREAK_BEFORE_ANSWERS: bool = true;

// ProblemOptions::default()
const DEFAULT_STARTING_DIFFICULTY: DifficultyCategory = DifficultyCategory::Intro;
const DEFAULT_ENDING_DIFFICULTY: DifficultyCategory = DifficultyCategory::Hard;
const DEFAULT_PROBLEM_COUNT: u8 = 20;

/// Denotes which chars are removed from any incoming strings
const DISALLOWED_CHARS: &str = "[]#\"'";

#[derive(Debug, PartialEq, Clone, Serialize)]
pub struct SanitizedTypstString(pub String);

impl<'de> Deserialize<'de> for SanitizedTypstString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let mut s = String::deserialize(deserializer)?;
        s.retain(|c| !DISALLOWED_CHARS.contains(c));
        Ok(Self(s))
    }
}

/// Which problems should we write out the solutions for?
///
/// All/None - Self-explanatory
/// First - Only the first problem of each problem kind
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ShowSolutions {
    All,
    None,
    First,
}

impl Display for ShowSolutions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShowSolutions::All => write!(f, "always"),
            ShowSolutions::None => write!(f, "never"),
            ShowSolutions::First => write!(f, "first"),
        }
    }
}

/// The valid paper sizes.
///
/// Having an enum for this makes it easier to validate correct sizes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PaperSize {
    A4,
    A5,
}

impl PaperSize {
    pub fn to_str(&self) -> &str {
        match self {
            PaperSize::A4 => "a4",
            PaperSize::A5 => "a5",
        }
    }
}

impl Display for PaperSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaperSize::A4 => write!(f, "a4"),
            PaperSize::A5 => write!(f, "a5"),
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, Default)]
pub enum SolutionDecoration {
    #[default]
    Fill,
    Border,
    None,
}

impl SolutionDecoration {
    pub fn to_typst(&self) -> &str {
        use SolutionDecoration::*;
        match self {
            Fill => "fill: solution_color,",
            Border => "stroke: solution_color,",
            None => "",
        }
    }
}

/// Information about what to include in the problem set
///
/// Should be included in the HTTP request in the form of a Vec<ProblemSetSpec>
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProblemOptions {
    /// Topics to draw problems from
    pub topics: Vec<i32>,
    /// Which problems to exclude from the generator
    #[serde(default)]
    pub exclusions: Vec<i32>,
    pub starting_difficulty: DifficultyCategory,
    pub ending_difficulty: DifficultyCategory,
    /// Number of problems
    pub n: u8,
}

impl Default for ProblemOptions {
    /// Mostly used for the /pdf/example endpoint
    fn default() -> ProblemOptions {
        ProblemOptions {
            topics: Vec::new(),
            exclusions: Vec::new(),
            starting_difficulty: DEFAULT_STARTING_DIFFICULTY,
            ending_difficulty: DEFAULT_ENDING_DIFFICULTY,
            n: DEFAULT_PROBLEM_COUNT,
        }
    }
}

/// Options that dictate how a QuestionSet should be formatted
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct QuestionSetFormattingOptions {
    pub question_columns: u8,
    pub heading: Option<SanitizedTypstString>,
    pub spacing: Option<u16>,
    pub pagebreak_after: bool,
}
impl Default for QuestionSetFormattingOptions {
    fn default() -> Self {
        QuestionSetFormattingOptions {
            question_columns: DEFAULT_QUESTION_COLUMNS,
            heading: DEFAULT_HEADING,
            spacing: DEFAULT_PROBLEM_SPACING,
            pagebreak_after: DEFAULT_PAGEBREAK_AFTER,
        }
    }
}

/// Options that concerns the document as a whole
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DocumentOptions {
    pub title: Option<SanitizedTypstString>,
    pub subtitle: Option<SanitizedTypstString>,
    pub name_field: bool,
    pub font_size: u8,
    pub answer_columns: u8,
    pub lang: Language,
    pub show_solutions: ShowSolutions,
    pub color: bool,
    pub paper_size: PaperSize,
    pub x_margin: u8,
    pub y_margin: u8,
    pub par_spacing: Option<u8>,
    pub max_prefix_group: u8,
    pub page_break_before_answers: bool,
    pub solution_decoration: SolutionDecoration,
    pub solution_fill_color: HexColor,
    pub solution_border_color: HexColor,
    pub solution_text_color: HexColor,
}

impl Default for DocumentOptions {
    fn default() -> Self {
        DocumentOptions {
            title: DEFAULT_TITLE,
            subtitle: DEFAULT_SUBTITLE,
            name_field: DEFAULT_NAME_FIELD,
            font_size: DEFAULT_FONT_SIZE,
            answer_columns: DEFAULT_ANSWER_COLUMNS,
            lang: DEFAULT_LANG,
            show_solutions: DEFAULT_SHOW_SOLUTIONS,
            color: DEFAULT_COLORS,
            paper_size: DEFAULT_PAPER_SIZE,
            x_margin: DEFAULT_X_MARGIN,
            y_margin: DEFAULT_Y_MARGIN,
            par_spacing: DEFAULT_PAR_SPACING,
            max_prefix_group: DEFAULT_MAX_PREFIX_GROUP,
            page_break_before_answers: DEFAULT_PAGE_BREAK_BEFORE_ANSWERS,
            solution_decoration: SolutionDecoration::default(),
            solution_fill_color: HexColor::default_solution_fill(DEFAULT_COLORS),
            solution_border_color: HexColor::default_solution_border(DEFAULT_COLORS),
            solution_text_color: HexColor::default_solution_text(DEFAULT_COLORS),
        }
    }
}

/// The amount of each problem that is expected to be generated after the picker has run.
#[derive(Debug, Serialize, Deserialize, Copy, Clone)]
pub struct ProblemCount {
    pub problem_id: i32,
    pub count: u8,
}

impl From<&ProblemForSelection> for ProblemCount {
    fn from(value: &ProblemForSelection) -> Self {
        Self {
            problem_id: value.problem_id,
            count: 0,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TopicCount {
    pub topic_id: i32,
    pub problem_counts: Vec<ProblemCount>,
}

/// This is the struct representing the information sent to the frontend, which lets the frontend
/// edit this data and return a [`ProblemDistribution`] of its own
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct ProblemDistribution(pub Vec<TopicCount>);

impl From<&Vec<ProblemForSelection>> for ProblemDistribution {
    fn from(problems: &Vec<ProblemForSelection>) -> Self {
        let mut topics: HashMap<i32, Vec<ProblemCount>> = HashMap::new();
        for problem in problems {
            topics
                .entry(problem.topic_id)
                .and_modify(|v| v.push(ProblemCount::from(problem)))
                .or_insert(vec![ProblemCount::from(problem)]);
        }
        Self(
            topics
                .into_iter()
                .map(|(k, v)| TopicCount {
                    topic_id: k,
                    problem_counts: v,
                })
                .collect(),
        )
    }
}
/// Information about what to include in the problem set
///
/// Should be included in the HTTP request in the form of a Vec<ProblemSetSpec>
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ProblemSetSpec {
    pub problem_distribution: ProblemDistribution,
    /// Typst rendering options
    #[serde(default)]
    pub formatting_options: QuestionSetFormattingOptions,
}

impl ProblemSetSpec {
    /// Mostly used for the /pdf/example endpoint
    pub fn new() -> ProblemSetSpec {
        ProblemSetSpec {
            problem_distribution: ProblemDistribution::default(),
            formatting_options: QuestionSetFormattingOptions::default(),
        }
    }
}

/// Helper struct for easier data grouping
pub struct ProblemForSelection {
    pub problem_id: i32,
    pub topic_id: i32,
    pub absolute_difficulty: AbsoluteDifficulty,
    pub relative_difficulty: RelativeDifficulty,
    /// How many times the problem will occur in the set (determined by [`get_count_per_problem()`])
    pub count: u8,
}

/// What the HTTP request is deserialized into
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PDFRequest {
    /// If another pdf was generated by the user in the same session, this is Some()
    pub previous_pdf: Option<i32>,
    pub sets: Vec<ProblemSetSpec>,
    #[serde(default)]
    pub document_options: DocumentOptions,
}
