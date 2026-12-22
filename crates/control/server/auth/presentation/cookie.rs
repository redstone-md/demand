use voltrs::prelude::*;

use crate::app::Services;
use crate::auth::application::SESSION_TTL;

/// The encrypted, httpOnly cookie that carries the session secret.
pub struct SessionCookie;

impl SessionCookie {
    pub const NAME: &'static str = "session";

    pub fn read(ctx: &Ctx) -> Option<String> {
        ctx.private_cookie(Self::NAME)
    }

    pub fn set(ctx: &Ctx, secret: String) -> Result<()> {
        let cookie = Cookie::new(Self::NAME, secret)
            .max_age(SESSION_TTL)
            .secure(ctx.state::<Services>().config.secure_cookies())
            .same_site(SameSite::Lax);
        ctx.set_private_cookie(cookie)
    }

    pub fn clear(ctx: &Ctx) {
        ctx.set_cookie(Cookie::removal(Self::NAME));
    }
}

/// Only same-site paths, so `?next=` cannot send users to another origin. Browsers drop tabs and line breaks
/// from URLs and read a backslash as `/`, so `/\t/evil.com` would still become `//evil.com`: such paths are refused.
pub fn local_path(path: Option<&str>, fallback: &str) -> String {
    match path {
        Some(path)
            if path.starts_with('/')
                && !path.starts_with("//")
                && !path.chars().any(|c| c == '\\' || c.is_ascii_control()) =>
        {
            path.to_owned()
        }
        _ => fallback.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::local_path;

    #[test]
    fn next_paths_stay_on_this_site() {
        assert_eq!(local_path(Some("/invite?token=a"), "/"), "/invite?token=a");
        for hostile in
            ["//evil.com", "/\\evil.com", "/\t/evil.com", "/\r\n/evil.com", "/\u{7f}/evil.com", "https://evil.com"]
        {
            assert_eq!(local_path(Some(hostile), "/"), "/", "{hostile:?}");
        }
    }
}
