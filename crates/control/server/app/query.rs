//! Query parameters of the page a loader renders.

use voltrs::Ctx;

/// A query parameter of the page being loaded. On a client navigation the loader runs inside
/// `/_volt/data?path=<page>`, where `ctx.query_param` reads that request's own query, so the
/// page's parameters are taken from the `path` value instead.
pub fn page_query(ctx: &Ctx, name: &str) -> Option<String> {
    if ctx.uri().path() != "/_volt/data" {
        return ctx.query_param(name);
    }
    let page = ctx.query_param("path")?;
    let (_, query) = page.split_once('?')?;
    url::form_urlencoded::parse(query.as_bytes()).find(|(key, _)| key == name).map(|(_, value)| value.into_owned())
}

/// The `page` of a list the reader is on, from 1.
pub fn page_number(ctx: &Ctx) -> u64 {
    page_query(ctx, "page").and_then(|page| page.parse().ok()).unwrap_or(1).max(1)
}
