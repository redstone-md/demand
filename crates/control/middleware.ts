import { type NextRequest, NextResponse } from "next/server";

// The locale prefix of a Russian page; matchers below must be literals, so both mirror `[i18n]` in volt.toml.
const PREFIX = /^\/(ru)(?=\/|$)/;

// A fast first check: without a session cookie or a token there is no point rendering a protected page.
// The Rust guards in server/auth/presentation/guards.rs still verify both on every loader and action.
export function middleware(request: NextRequest) {
  if (request.cookies.get("session")) return NextResponse.next();
  if (/^bearer\s+dmd_(pat|oat)_/i.test(request.headers.get("authorization") ?? "")) return NextResponse.next();
  // Sign-in opens in the page's language; `next` stays unprefixed, since the redirect after it keeps the locale.
  const path = request.nextUrl.pathname;
  const locale = PREFIX.exec(path)?.[1];
  const url = new URL(locale ? `/${locale}/sign-in` : "/sign-in", request.url);
  // The query is kept so links such as /invite?token=… still work after signing in.
  url.searchParams.set("next", (locale ? path.slice(locale.length + 1) || "/" : path) + request.nextUrl.search);
  return NextResponse.redirect(url);
}

export const config = {
  matcher: [
    "/dashboard/:path*",
    "/welcome",
    "/tour",
    "/settings/:path*",
    "/admin/:path*",
    "/:locale(ru)/dashboard/:path*",
    "/:locale(ru)/welcome",
    "/:locale(ru)/tour",
    "/:locale(ru)/settings/:path*",
    "/:locale(ru)/admin/:path*",
  ],
};
