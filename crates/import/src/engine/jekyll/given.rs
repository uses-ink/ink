use std::collections::BTreeMap;

use crate::rule::Rule;
use crate::said::Said;
use crate::table::Value;

/// How the addresses of posts and of each collection are made: what the settings say for all of a kind comes before what they
/// say of the collection. <https://jekyllrb.com/docs/configuration/front-matter-defaults/>
pub fn patterns(defaults: &Value, collections: &Value) -> BTreeMap<String, String> {
    let at = |value: &Value, path: &[&str]| value.at(path).and_then(Value::word);
    let of = |(name, one): (&String, &Value)| Some((name.clone(), at(one, &["permalink"])?));
    let mut patterns: BTreeMap<_, _> = collections.entries().filter_map(of).collect();
    for rule in defaults.items().iter().filter(|rule| at(rule, &["scope", "path"]).is_none()) {
        patterns.extend(at(rule, &["scope", "type"]).zip(at(rule, &["values", "permalink"])));
    }
    patterns
}

/// What the settings say for all pages of a kind whose address begins so: <https://jekyllrb.com/docs/configuration/front-matter-defaults/>
pub fn rule(one: &Value) -> Option<Rule> {
    let scope = |name: &str| one.at(&["scope", name]).and_then(Value::word);
    let Some(Value::Table(given)) = one.at(&["values"]) else { return None };
    Some(Rule::start("defaults", &scope("path").unwrap_or_default())?.of(scope("type")).given(given.clone()))
}

/// What is no part of the site, where a name is the start of any:
/// <https://github.com/jekyll/jekyll/blob/v4.4.1/lib/jekyll/entry_filter.rb#L107>
pub fn excluded(said: &mut Said) -> impl Iterator<Item = Rule> + use<> {
    let starts = said.words(&["exclude"]).unwrap_or_default();
    starts.into_iter().filter_map(|start| Rule::start("exclude", &start))
}
