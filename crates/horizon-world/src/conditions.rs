//! NeoForge's load conditions (`neoforge:conditions`): a data file that has
//! the key loads only when every condition in it holds, and is silently
//! absent otherwise, as NeoForge's `ICondition` does.
use serde_json::Value;

/// Whether `v`'s `neoforge:conditions` all hold; a file without the key
/// loads, one with an unknown condition type doesn't.
pub fn conditions_hold(v: &Value) -> bool {
    fn hold(c: &Value) -> bool {
        let all = |key: &str| {
            c[key]
                .as_array()
                .into_iter()
                .flatten()
                .all(hold)
        };
        match c["type"].as_str() {
            Some("neoforge:true") => true,
            // An unknown child fails the file: `not` of it is not a pass.
            Some("neoforge:not") => known(&c["value"]) && !hold(&c["value"]),
            Some("neoforge:and") => all("values"),
            Some("neoforge:or") => {
                let values: Vec<&Value> = c["values"].as_array().into_iter().flatten().collect();
                values.iter().all(|v| known(v)) && values.iter().any(|v| hold(v))
            }
            _ => false,
        }
    }
    v["neoforge:conditions"]
        .as_array()
        .into_iter()
        .flatten()
        .all(hold)
}

/// Whether the condition's kind is one the game knows; an unknown kind
/// anywhere in the tree leaves the file out, through `not` and the
/// combinators alike.
fn known(c: &Value) -> bool {
    if !matches!(
        c["type"].as_str(),
        Some("neoforge:true")
            | Some("neoforge:not")
            | Some("neoforge:and")
            | Some("neoforge:or")
    ) {
        return false;
    }
    // The whole tree must be known, not only this node: an unknown kind
    // nested inside `not` or a combinator leaves the file out too.
    match c["type"].as_str() {
        Some("neoforge:not") => known(&c["value"]),
        Some("neoforge:and") | Some("neoforge:or") => {
            c["values"].as_array().into_iter().flatten().all(known)
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn file(conditions: Value) -> Value {
        json!({"neoforge:conditions": conditions})
    }

    #[test]
    fn a_file_without_conditions_loads() {
        assert!(conditions_hold(&json!({"type": "minecraft:crafting"})));
    }

    #[test]
    fn true_loads_and_unknown_kinds_do_not() {
        assert!(conditions_hold(&file(json!([{"type": "neoforge:true"}]))));
        assert!(!conditions_hold(&file(json!([{"type": "neoforge:future_thing"}]))));
        assert!(!conditions_hold(&file(json!([{"type": "neoforge:conditions"}]))));
    }

    #[test]
    fn not_and_or_combine_and_all_must_hold() {
        let yes = json!({"type": "neoforge:true"});
        let no = json!({"type": "neoforge:not", "value": yes.clone()});
        assert!(!conditions_hold(&file(json!([no.clone()]))));
        assert!(conditions_hold(&file(json!([
            yes.clone(),
            {"type": "neoforge:or", "values": [no.clone(), yes.clone()]}
        ]))));
        assert!(!conditions_hold(&file(json!([yes.clone(), no.clone()]))));
        assert!(!conditions_hold(&file(json!([
            {"type": "neoforge:and", "values": [yes.clone(), no.clone()]}
        ]))));
        assert!(!conditions_hold(&file(json!([
            {"type": "neoforge:or", "values": [no.clone(), no]}
        ]))));
    }

    #[test]
    fn an_unknown_kind_nested_in_the_tree_leaves_the_file_out() {
        // `not` of `not` of an unknown: the unknown is two levels down.
        let nested_not = file(json!([
            {"type": "neoforge:not", "value":
                {"type": "neoforge:not", "value":
                    {"type": "example:unknown"}}}
        ]));
        assert!(!conditions_hold(&nested_not));
        // `or` with a `true` beside a `not` of an unknown: one child is
        // known-true, but the other's subtree holds an unknown.
        let nested_or = file(json!([
            {"type": "neoforge:or", "values": [
                {"type": "neoforge:true"},
                {"type": "neoforge:not", "value":
                    {"type": "example:unknown"}}
            ]}
        ]));
        assert!(!conditions_hold(&nested_or));
    }
}
