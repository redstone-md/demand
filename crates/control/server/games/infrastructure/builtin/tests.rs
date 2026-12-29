use std::collections::HashSet;

use demand_eggs::Variable;

use super::*;
use crate::games::application::disk_gb;
use crate::games::domain::{SettingControl, Words};
use crate::machines::domain::{AUTO_DISK_GB, STEAM_DISK_GB};

#[test]
fn every_built_in_egg_parses_under_its_own_id() {
    let mut ids = HashSet::new();
    for source in BUILTIN_EGGS {
        let egg = Egg::parse(source).unwrap_or_else(|error| panic!("{error}"));
        assert!(ids.insert(egg.id), "{} shares its id with another egg", egg.name);
        assert!(!egg.images.is_empty(), "{} has no runtime image", egg.name);
    }
}

#[test]
fn a_game_steam_installs_gets_the_larger_disk_even_without_its_marker() {
    let disk = |name: &str| {
        let eggs = BUILTIN_EGGS.iter().map(|source| Egg::parse(source).unwrap());
        disk_gb(&eggs.into_iter().find(|egg| egg.name.contains(name)).unwrap())
    };
    assert_eq!((disk("Rust"), disk("HumanitZ"), disk("TeamSpeak")), (STEAM_DISK_GB, STEAM_DISK_GB, AUTO_DISK_GB));
}

/// Lists everything at once, so a new game is written in one go.
#[test]
fn every_built_in_setting_is_explained() {
    let mut problems = Vec::new();
    for (source, text) in BUILTIN_EGGS.iter().zip(GUIDES) {
        let egg = Egg::parse(source).unwrap();
        match parse(text) {
            Ok(guide) => problems.extend(check(&egg, &guide).into_iter().map(|line| format!("{}: {line}", egg.name))),
            Err(error) => problems.push(format!("{}: {error}", egg.name)),
        }
    }
    assert!(problems.is_empty(), "{} problems\n{}", problems.len(), problems.join("\n"));
}

fn check(egg: &Egg, guide: &GameGuide) -> Vec<String> {
    let mut problems = Vec::new();
    if guide.memory.is_none() || guide.about.as_ref().is_none_or(|about| !translated(about, 200)) {
        problems.push("needs `about` in both languages and `memory`".to_owned());
    }
    let known: HashSet<_> = egg.variables.iter().map(|variable| variable.env.as_str()).collect();
    problems.extend(
        guide
            .settings
            .iter()
            .filter(|own| !known.contains(own.env.as_str()))
            .map(|own| format!("{} is not in the egg", own.env)),
    );
    let visible = egg.variables.iter().filter(|variable| variable.viewable);
    problems.extend(visible.filter_map(|variable| Some(format!("{} {}", variable.env, wrong(guide, variable)?))));
    problems
}

fn wrong(guide: &GameGuide, variable: &Variable) -> Option<String> {
    let explained = |guide: &GameGuide| guide.settings.iter().any(|own| own.env == variable.env);
    if !explained(guide) && !explained(&COMMON_GUIDE) {
        return Some("is not explained".into());
    }
    let setting = guide.setting(&COMMON_GUIDE, variable);
    if !translated(&setting.label, 48) || setting.hint.is_some_and(|hint| !translated(&hint, 220)) {
        return Some("needs both languages, a label of at most 48 characters and a hint of at most 220".into());
    }
    let default = &variable.default;
    // A required value without a default is one only the owner has.
    if !default.is_empty()
        && let Err(failure) = variable.check(default)
    {
        return Some(format!("has a default that {failure}"));
    }
    match setting.control {
        SettingControl::Switch { on, off } if ![&on, &off].contains(&default) && !default.is_empty() => {
            Some(format!("is {default} by default, which is neither {on} nor {off}"))
        }
        SettingControl::Switch { on, off } => [on, off].iter().find_map(|value| variable.check(value).err()),
        SettingControl::Select { options } if !options.iter().any(|option| &option.value == default) => {
            Some(format!("has a default that is not one of its options: {default}"))
        }
        SettingControl::Select { options } | SettingControl::Suggest { options } => options
            .iter()
            .find(|option| !translated(&option.label, 60) || variable.check(&option.value).is_err())
            .map(|option| format!("has an option without a name or against the rules: {}", option.value)),
        _ => None,
    }
}

fn translated(words: &Words, max: usize) -> bool {
    [&words.en, &words.ru].iter().all(|text| !text.trim().is_empty() && text.chars().count() <= max)
}
