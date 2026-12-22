use voltrs::prelude::*;

use crate::app::localized;
use crate::setup::Setup;

/// Leads every page of an instance without accounts to the setup. Assets, actions and the OAuth round trip pass.
pub async fn gate(ctx: Ctx) -> Option<Response> {
    let page = matches!(ctx.method().as_str(), "GET" | "HEAD")
        && ctx.header("accept").is_some_and(|accept| accept.contains("text/html"));
    if !page || passes(ctx.path(), ctx.locale()) {
        return None;
    }
    match ctx.state::<Setup>().service.waits().await {
        Ok(true) => {
            let locale = if ctx.path() == plain(ctx.path(), ctx.locale()) { "" } else { ctx.locale() };
            Some(Response::redirect(StatusCode::FOUND, &localized(locale, "/setup")))
        }
        Ok(false) => None,
        Err(error) => {
            voltrs::log::error(&format!("cannot tell whether this instance is set up: {}", error.message()));
            None
        }
    }
}

/// `path` without the prefix of `locale`.
fn plain<'a>(path: &'a str, locale: &str) -> &'a str {
    let rest = path.strip_prefix('/').and_then(|rest| rest.strip_prefix(locale));
    rest.filter(|rest| !locale.is_empty() && (rest.is_empty() || rest.starts_with('/'))).unwrap_or(path)
}

fn passes(path: &str, locale: &str) -> bool {
    let path = plain(path, locale);
    path == "/setup" || path.starts_with("/_volt/") || path.starts_with("/auth/")
}

#[cfg(test)]
mod tests {
    use super::passes;

    #[test]
    fn only_the_setup_and_what_it_needs_pass_the_gate() {
        for (path, locale) in
            [("/setup", "en"), ("/ru/setup", "ru"), ("/auth/github/callback", "en"), ("/_volt/x", "en")]
        {
            assert!(passes(path, locale), "{path}");
        }
        for (path, locale) in [("/", "en"), ("/ru", "ru"), ("/sign-up", "en"), ("/setups", "en"), ("/ru/setup", "en")] {
            assert!(!passes(path, locale), "{path}");
        }
    }
}
