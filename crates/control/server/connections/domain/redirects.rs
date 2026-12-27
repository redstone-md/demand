//! Where an app may take its access: an `https` page, or a program on the person's own computer.

use url::{Host, Url};

const MAX_LENGTH: usize = 500;

/// Whether an app may register `uri`.
pub fn acceptable(uri: &str) -> bool {
    let Ok(url) = Url::parse(uri) else { return false };
    uri.len() <= MAX_LENGTH
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && (url.scheme() == "https" && url.host().is_some() || is_local(&url))
}

/// Whether `asked` is the registered `uri`. A program on the computer listens on any free port, so the port of
/// its address does not count (RFC 8252, section 7.3).
pub fn matches(uri: &str, asked: &str) -> bool {
    if uri == asked {
        return true;
    }
    let (Ok(mut uri), Ok(mut asked)) = (Url::parse(uri), Url::parse(asked)) else { return false };
    is_local(&uri) && is_local(&asked) && uri.set_port(None).is_ok() && asked.set_port(None).is_ok() && uri == asked
}

/// The site an address belongs to, for people to check.
pub fn host(uri: &str) -> String {
    Url::parse(uri).ok().and_then(|url| url.host_str().map(str::to_owned)).unwrap_or_default()
}

/// Whether the address is a program on the person's own computer.
pub fn local(uri: &str) -> bool {
    Url::parse(uri).is_ok_and(|url| is_local(&url))
}

fn is_local(url: &Url) -> bool {
    url.scheme() == "http"
        && match url.host() {
            Some(Host::Domain(name)) => name == "localhost",
            Some(Host::Ipv4(address)) => address.is_loopback(),
            Some(Host::Ipv6(address)) => address.is_loopback(),
            None => false,
        }
}

#[cfg(test)]
mod tests {
    use super::{acceptable, matches};

    #[test]
    fn only_https_pages_and_programs_on_this_computer_are_accepted() {
        for good in
            ["https://chatgpt.com/connector/oauth/abc", "http://127.0.0.1:33418/", "http://localhost:3/callback"]
        {
            assert!(acceptable(good), "{good}");
        }
        for bad in [
            "http://evil.com/",
            "javascript:alert(1)",
            "data:text/html,x",
            "https://a.com/#x",
            "https://chatgpt.com@evil.com/",
            "http://localhost.evil.com/",
            "/callback",
        ] {
            assert!(!acceptable(bad), "{bad}");
        }
    }

    #[test]
    fn an_address_matches_exactly_but_for_the_port_on_this_computer() {
        assert!(matches("https://a.com/cb", "https://a.com/cb"));
        assert!(!matches("https://a.com/cb", "https://a.com/cb/x"));
        assert!(!matches("https://a.com/cb", "https://a.com:444/cb"));
        assert!(matches("http://127.0.0.1/cb", "http://127.0.0.1:51004/cb"));
        assert!(!matches("http://127.0.0.1/cb", "http://127.0.0.1:51004/other"));
        assert!(!matches("http://localhost/cb", "http://127.0.0.1/cb"));
    }
}
