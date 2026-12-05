use refined_type::rule::Rule;
use refined_type::result::Error;
use refined_type::Refined;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartsWithSlashRule;

impl Rule for StartsWithSlashRule {
    type Item = String;

    fn validate(target: Self::Item) -> std::result::Result<Self::Item, Error<Self::Item>> {
        if target.starts_with('/') {
            Ok(target)
        } else {
            Err(Error::new(target, "The path must start with '/'"))
        }
    }
}

pub type SafeVirtualPath = Refined<StartsWithSlashRule>;
