use crate::config::merge::Merge;
use indexmap::IndexMap;
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use strum::Display;

/// Commit categories based on conventional commit types, used for grouping
/// changes in the changelog.
#[derive(
    Debug,
    Copy,
    Clone,
    Display,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    Hash,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Group {
    Breaking,
    Feature,
    Fix,
    Revert,
    Refactor,
    Performance,
    Documentation,
    Style,
    Test,
    Chore,
    CI,
    Miscellaneous,
}

/// Highest accepted [`Parser::order`].
///
/// Order is rendered into a fixed two-digit sort tag, so lexicographic
/// ordering only matches numeric ordering while every value is two digits
/// wide (`"99"` would otherwise sort after `"100"`).
pub const MAX_PARSER_ORDER: u8 = 99;

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parser {
    #[schemars(with = "String")]
    #[serde(default, with = "serde_regex")]
    pub pattern: Option<Regex>,
    pub title: Option<String>,
    pub skip: Option<bool>,
    /// Position of this group in the changelog, `0`-`99`, lowest first.
    /// Groups sharing an order are ordered by title.
    #[schemars(range(min = 0, max = 99))]
    pub order: Option<u8>,
}

impl Parser {
    pub fn new(
        pattern: Option<Regex>,
        title: String,
        skip: bool,
        order: u8,
    ) -> Self {
        Self {
            pattern,
            title: Some(title),
            skip: Some(skip),
            order: Some(order),
        }
    }

    pub fn is_match(&self, msg: &str) -> bool {
        self.pattern.as_ref().is_some_and(|p| p.is_match(msg))
    }

    /// The value stored on [`Commit::group`][crate::orchestrator::Commit],
    /// which is both the changelog heading and its sort key: the title
    /// prefixed with a `<!-- NN -->` tag built from [`Self::order`].
    ///
    /// The default template sorts on this string and strips the tag before
    /// rendering, so `order` controls heading order without appearing in the
    /// changelog. Resolution and validation guarantee an `order` is present;
    /// the fallback only keeps an unvalidated parser from claiming first
    /// position.
    pub fn group_title(&self) -> String {
        format!(
            "<!-- {:02} -->{}",
            self.order.unwrap_or(MAX_PARSER_ORDER),
            self.title.as_deref().unwrap_or_default()
        )
    }

    pub fn title_and_skip(&self) -> (String, bool) {
        (self.group_title(), self.skip.unwrap_or_default())
    }
}

impl Merge for Parser {
    fn merge(self, fallback: Self) -> Self {
        Self {
            pattern: self.pattern.or(fallback.pattern),
            title: self.title.or(fallback.title),
            skip: self.skip.or(fallback.skip),
            order: self.order.or(fallback.order),
        }
    }
}

pub static NAMED_PARSERS: LazyLock<IndexMap<Group, Parser>> =
    LazyLock::new(|| {
        let chore_regex = Regex::new(r"^chore").unwrap();
        let ci_regex = Regex::new(r"^ci").unwrap();
        let doc_regex = Regex::new(r"^doc").unwrap();
        let feat_regex = Regex::new(r"^feat").unwrap();
        let fix_regex = Regex::new(r"^fix").unwrap();
        let perf_regex = Regex::new(r"^perf").unwrap();
        let refactor_regex = Regex::new(r"^refactor").unwrap();
        let revert_regex = Regex::new(r"^revert").unwrap();
        let style_regex = Regex::new(r"^style").unwrap();
        let test_regex = Regex::new(r"^test").unwrap();
        let misc_regex = Regex::new(r".*").unwrap();
        IndexMap::from([
            (
                Group::Breaking,
                Parser::new(None, "❌ Breaking".into(), false, 0),
            ),
            (
                Group::Feature,
                Parser::new(Some(feat_regex), "🚀 Features".into(), false, 1),
            ),
            (
                Group::Fix,
                Parser::new(Some(fix_regex), "🐛 Bug Fixes".into(), false, 2),
            ),
            (
                Group::Revert,
                Parser::new(Some(revert_regex), "◀️ Revert".into(), false, 3),
            ),
            (
                Group::Refactor,
                Parser::new(
                    Some(refactor_regex),
                    "🚜 Refactor".into(),
                    false,
                    4,
                ),
            ),
            (
                Group::Performance,
                Parser::new(
                    Some(perf_regex),
                    "⚡ Performance".into(),
                    false,
                    5,
                ),
            ),
            (
                Group::Documentation,
                Parser::new(
                    Some(doc_regex),
                    "📚 Documentation".into(),
                    false,
                    6,
                ),
            ),
            (
                Group::Style,
                Parser::new(Some(style_regex), "🎨 Styling".into(), false, 7),
            ),
            (
                Group::Test,
                Parser::new(Some(test_regex), "🧪 Testing".into(), false, 8),
            ),
            (
                Group::Chore,
                Parser::new(Some(chore_regex), "🧹 Chore".into(), false, 9),
            ),
            (
                Group::CI,
                Parser::new(Some(ci_regex), "⏩ CI/CD".into(), false, 10),
            ),
            (
                Group::Miscellaneous,
                Parser::new(
                    Some(misc_regex),
                    "⚙️ Miscellaneous Tasks".into(),
                    false,
                    11,
                ),
            ),
        ])
    });

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ParserList(pub Vec<Parser>);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_equality() {
        assert_eq!(Group::Feature, Group::Feature);
        assert_eq!(Group::Fix, Group::Fix);
        assert_eq!(Group::Breaking, Group::Breaking);
        assert_ne!(Group::Feature, Group::Fix);
        assert_ne!(Group::Breaking, Group::Miscellaneous);
    }

    #[test]
    fn test_group_serialization() {
        let test_cases = vec![
            (Group::Breaking, "breaking"),
            (Group::Feature, "feature"),
            (Group::Fix, "fix"),
            (Group::Revert, "revert"),
            (Group::Refactor, "refactor"),
            (Group::Performance, "performance"),
            (Group::Documentation, "documentation"),
            (Group::Style, "style"),
            (Group::Test, "test"),
            (Group::Chore, "chore"),
            (Group::CI, "ci"),
            (Group::Miscellaneous, "miscellaneous"),
        ];

        for (group, expected) in test_cases {
            let json = serde_json::to_string(&group)
                .expect("Failed to serialize group");
            assert!(
                json.contains(expected),
                "Group {:?} should serialize to contain '{}'",
                group,
                expected
            );
        }
    }
}
