use voltrs::prelude::*;

use crate::app::Services;

/// Keeps the setup code of the link in the browser, encrypted, so a reload or a change of language does not ask
/// for it again and the address bar need not show it.
pub struct SetupCookie;

impl SetupCookie {
    const NAME: &'static str = "setup_code";
    const TTL: i64 = 24 * 60 * 60;

    pub fn read(ctx: &Ctx) -> Option<String> {
        ctx.private_cookie(Self::NAME)
    }

    pub fn set(ctx: &Ctx, code: String) -> Result<()> {
        let cookie = Cookie::new(Self::NAME, code)
            .max_age(Self::TTL)
            .secure(ctx.state::<Services>().config.secure_cookies())
            .same_site(SameSite::Lax);
        ctx.set_private_cookie(cookie)
    }

    pub fn clear(ctx: &Ctx) {
        ctx.set_cookie(Cookie::removal(Self::NAME));
    }
}
