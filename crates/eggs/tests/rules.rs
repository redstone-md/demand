//! Variable values checked against the Laravel rules eggs ship with.

use demand_eggs::{Egg, Variable};

fn variable(rules: &[&str]) -> Variable {
    Variable {
        name: "Value".into(),
        description: String::new(),
        env: "VALUE".into(),
        default: String::new(),
        viewable: true,
        editable: true,
        rules: rules.iter().map(|rule| (*rule).to_owned()).collect(),
        sort: None,
    }
}

#[test]
fn lengths_apply_to_text_and_bounds_to_numbers() {
    let name = variable(&["required", "string", "max:5"]);
    assert_eq!(name.check(""), Err("is required".into()));
    assert_eq!(name.check("abcdef"), Err("must be at most 5 characters".into()));
    assert!(name.check("abc").is_ok());
    let port = variable(&["required", "integer", "between:1024,65535"]);
    assert!(port.check("25565").is_ok());
    assert_eq!(port.check("80"), Err("must be between 1024 and 65535".into()));
    assert_eq!(port.check("a"), Err("must be a whole number".into()));
    let ratio = variable(&["numeric", "max:10"]);
    assert_eq!(ratio.check("NaN"), Err("must be a number".into()));
    assert_eq!(ratio.check("inf"), Err("must be a number".into()));
}

#[test]
fn optional_values_skip_the_other_rules_when_empty() {
    assert!(variable(&["nullable", "integer"]).check("").is_ok());
    assert_eq!(variable(&["required", "string"]).check("   "), Err("is required".into()));
    assert_eq!(variable(&["url"]).check("http://"), Err("must be a URL".into()));
    assert_eq!(variable(&["in:survival,creative"]).check("hardcore"), Err("must be one of: survival, creative".into()));
}

#[test]
fn regex_rules_keep_alternations_from_a_rule_string() {
    let egg = Egg::parse(
        r#"{"meta":{"version":"PTDL_v2"},"name":"Test","author":"a@b.c","startup":"run",
            "config":{"stop":"stop"},
            "variables":[{"name":"Mode","env_variable":"MODE","default_value":"on",
                          "rules":"required|regex:/^(on|off)$/i"}]}"#,
    )
    .unwrap();
    let mode = &egg.variables[0];
    assert_eq!(mode.rules, ["required", "regex:/^(on|off)$/i"]);
    assert!(mode.check("OFF").is_ok());
    assert_eq!(mode.check("maybe"), Err("has an invalid format".into()));
}

#[test]
fn an_escaped_delimiter_does_not_end_a_regex_rule() {
    let egg = Egg::parse(
        r#"{"meta":{"version":"PTDL_v2"},"name":"Test","author":"a@b.c","startup":"run",
            "config":{"stop":"stop"},
            "variables":[{"name":"Path","env_variable":"DIR","default_value":"a/b",
                          "rules":"required|regex:/^(a\\/|b)+$/"}]}"#,
    )
    .unwrap();
    let path = &egg.variables[0];
    assert_eq!(path.rules, ["required", r"regex:/^(a\/|b)+$/"]);
    assert!(path.check("a/b").is_ok());
    assert_eq!(path.check("c"), Err("has an invalid format".into()));
}

#[test]
fn regex_rules_keep_spaces_and_end_before_the_next_rule() {
    let egg = Egg::parse(
        r#"{"meta":{"version":"PTDL_v2"},"name":"Test","author":"a@b.c","startup":"run",
            "config":{"stop":"stop"},
            "variables":[
                {"name":"A","env_variable":"A","default_value":"x z","rules":"required|regex:/^x( |y)z$/"},
                {"name":"B","env_variable":"B","default_value":"a","rules":"required|regex:/^a$/D|max:3"}]}"#,
    )
    .unwrap();
    assert_eq!(egg.variables[0].rules, ["required", "regex:/^x( |y)z$/"]);
    assert!(egg.variables[0].check("x z").is_ok());
    assert_eq!(egg.variables[1].rules, ["required", "regex:/^a$/D", "max:3"]);
    assert_eq!(egg.variables[1].check("xxxx"), Err("must be at most 3 characters".into()));
}
