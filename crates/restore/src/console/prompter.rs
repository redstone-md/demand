//! Prompts on the terminal. Without one, a missing value is an error that names the flag to pass.

use std::io::IsTerminal;

use anyhow::{Result, bail};
use dialoguer::theme::ColorfulTheme;
use dialoguer::{Input, Password, Select};

pub struct Prompter {
    interactive: bool,
    theme: ColorfulTheme,
}

impl Prompter {
    /// Interactive when both stdin and stderr are a terminal, so piped and scripted runs never wait.
    pub fn detect() -> Self {
        Self {
            interactive: std::io::stdin().is_terminal() && std::io::stderr().is_terminal(),
            theme: Default::default(),
        }
    }

    pub fn interactive(&self) -> bool {
        self.interactive
    }

    /// The index of the chosen item.
    pub fn select(&self, prompt: &str, items: &[String], default: usize, flag: &str) -> Result<usize> {
        self.require(prompt, flag)?;
        Ok(Select::with_theme(&self.theme).with_prompt(prompt).items(items).default(default).interact()?)
    }

    pub fn text(&self, prompt: &str, default: Option<&str>, flag: &str) -> Result<String> {
        self.require(prompt, flag)?;
        let mut input = Input::<String>::with_theme(&self.theme).with_prompt(prompt);
        if let Some(default) = default {
            input = input.default(default.to_owned());
        }
        Ok(input.interact_text()?.trim().to_owned())
    }

    /// A hidden answer; `optional` accepts an empty one.
    pub fn secret(&self, prompt: &str, optional: bool, flag: &str) -> Result<String> {
        self.require(prompt, flag)?;
        Ok(Password::with_theme(&self.theme).with_prompt(prompt).allow_empty_password(optional).interact()?)
    }

    fn require(&self, prompt: &str, flag: &str) -> Result<()> {
        if !self.interactive {
            bail!("{prompt}: not a terminal, pass {flag}");
        }
        Ok(())
    }
}
