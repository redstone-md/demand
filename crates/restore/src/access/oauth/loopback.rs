//! The redirect target of a desktop sign-in (RFC 8252): a one-shot HTTP listener on 127.0.0.1 that takes the
//! provider's redirect and answers the browser with a short page.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};

use anyhow::{Context, Result, bail};
use oauth2::url::Url;

const CALLBACK: &str = "/callback";
const DONE: &str = "Sign-in received. You can close this tab and return to demand-restore.";
const REFUSED: &str = "Sign-in failed. Return to demand-restore for details.";

pub struct Loopback {
    listener: TcpListener,
}

impl Loopback {
    /// Listens on `port`, or a free port when it is 0.
    pub fn bind(port: u16) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .with_context(|| format!("cannot listen on 127.0.0.1:{port} for the sign-in"))?;
        Ok(Self { listener })
    }

    pub fn redirect_uri(&self) -> Result<String> {
        Ok(format!("http://127.0.0.1:{}{CALLBACK}", self.listener.local_addr()?.port()))
    }

    /// Waits for the redirect and returns its code once its `state` matches; other requests, such as the
    /// browser asking for a favicon, get a 404 and the wait goes on.
    pub fn code(&self, state: &str) -> Result<String> {
        loop {
            let (stream, _) = self.listener.accept().context("the sign-in callback failed")?;
            let Some(query) = callback_query(&stream)? else {
                respond(stream, "404 Not Found", "Not found.");
                continue;
            };
            let value = |name: &str| query.query_pairs().find(|(key, _)| key == name).map(|(_, value)| value);
            if let Some(error) = value("error") {
                respond(stream, "400 Bad Request", REFUSED);
                bail!("the provider refused the sign-in: {error}");
            }
            if value("state").as_deref() != Some(state) {
                respond(stream, "400 Bad Request", REFUSED);
                bail!("the sign-in answer does not belong to this sign-in; start again");
            }
            let code = value("code").context("the provider sent no authorization code")?.into_owned();
            respond(stream, "200 OK", DONE);
            return Ok(code);
        }
    }
}

/// The request's URL when it is a GET of the callback path.
fn callback_query(stream: &TcpStream) -> Result<Option<Url>> {
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).context("cannot read the sign-in callback")?;
    let Some(target) = line.strip_prefix("GET ").and_then(|rest| rest.split_whitespace().next()) else {
        return Ok(None);
    };
    let url = Url::parse(&format!("http://127.0.0.1{target}")).context("the sign-in callback is malformed")?;
    Ok((url.path() == CALLBACK).then_some(url))
}

fn respond(mut stream: TcpStream, status: &str, text: &str) {
    let body = format!("<!doctype html><meta charset=\"utf-8\"><title>demand-restore</title><p>{text}</p>");
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    // The browser may have gone; the outcome is decided by what the redirect carried, not by this answer.
    let _ = stream.write_all(response.as_bytes());
}
