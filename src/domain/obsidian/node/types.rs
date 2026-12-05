use refined_type::rule::NonEmptyString;
use serde_json::Value;

pub type SafeVirtualPath = NonEmptyString;

#[derive(Debug, Clone, PartialEq)]
pub struct Frontmatter(pub Option<Value>);
