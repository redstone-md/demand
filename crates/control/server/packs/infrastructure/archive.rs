//! Reads one file and the list of names out of a ZIP archive on a file server, without downloading the rest:
//! packs are hundreds of megabytes, and their index is a few kilobytes.

use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

use bytes::Bytes;
use reqwest::header::{CONTENT_RANGE, RANGE};
use reqwest::{Client, StatusCode, redirect};
use tokio::runtime::Handle;
use zip::ZipArchive;

use crate::packs::domain::download_allowed;

const TIMEOUT: Duration = Duration::from_secs(30);
const BLOCK: u64 = 512 * 1024;
/// Blocks one archive may cost: its list of names and one text.
const MAX_BLOCKS: usize = 128;
const MAX_TEXT: u64 = 16 << 20;
const MAX_ENTRIES: usize = 200_000;
const UNREADABLE: &str = "The pack's archive cannot be read right now; try again in a minute.";

/// What an archive holds.
pub struct Listing {
    pub entries: Vec<String>,
    /// The file asked for, when it is there.
    pub text: Option<String>,
}

pub struct ArchiveReader {
    http: Client,
    allowed: fn(&str) -> bool,
}

impl ArchiveReader {
    pub fn new() -> Self {
        Self::with(download_allowed)
    }

    fn with(allowed: fn(&str) -> bool) -> Self {
        let policy = redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() < 5 && allowed(attempt.url().as_str()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        let http = Client::builder().timeout(TIMEOUT).redirect(policy).build().unwrap_or_default();
        Self { http, allowed }
    }

    /// The names in the archive at `url` and the text of `file`.
    pub async fn read(&self, url: &str, file: &str) -> Result<Listing, String> {
        if !(self.allowed)(url) {
            return Err("The pack's archive is on a site packs may not load files from.".into());
        }
        let (http, url, file) = (self.http.clone(), url.to_owned(), file.to_owned());
        let handle = Handle::current();
        tokio::task::spawn_blocking(move || {
            let remote = Remote::open(handle, http, url)?;
            listing(remote, &file).map_err(|_| UNREADABLE.to_owned())
        })
        .await
        .map_err(|_| UNREADABLE.to_owned())?
    }
}

/// The names in an archive on this machine's disk and the text of `file`.
pub async fn read_local(path: PathBuf, file: &'static str) -> Result<Listing, String> {
    let read = tokio::task::spawn_blocking(move || listing(std::fs::File::open(path)?, file));
    read.await.ok().and_then(Result::ok).ok_or_else(|| "The file is not a readable archive.".to_owned())
}

fn listing(source: impl Read + Seek, file: &str) -> zip::result::ZipResult<Listing> {
    let mut archive = ZipArchive::new(source)?;
    if archive.len() > MAX_ENTRIES {
        return Err(io::Error::other("too many entries").into());
    }
    // The names come from the list at the archive's end; opening an entry would fetch the block it lies in.
    let mut entries = Vec::with_capacity(archive.len());
    for name in archive.file_names() {
        entries.push(name?.replace('\\', "/"));
    }
    entries.retain(|name| !name.ends_with('/'));
    let text = match archive.by_name(file) {
        Ok(entry) => {
            let mut text = String::new();
            entry.take(MAX_TEXT).read_to_string(&mut text)?;
            Some(text)
        }
        Err(zip::result::ZipError::FileNotFound) => None,
        Err(error) => return Err(error),
    };
    Ok(Listing { entries, text })
}

/// A file on a server that answers ranges, as something `ZipArchive` can read. Lives on a blocking thread.
struct Remote {
    handle: Handle,
    http: Client,
    url: String,
    length: u64,
    position: u64,
    blocks: HashMap<u64, Bytes>,
}

impl Remote {
    fn open(handle: Handle, http: Client, url: String) -> Result<Self, String> {
        let mut remote = Self { handle, http, url, length: 0, position: 0, blocks: HashMap::new() };
        let (length, _) = remote.fetch(0, 0).map_err(|_| UNREADABLE.to_owned())?;
        remote.length = length;
        Ok(remote)
    }

    /// The bytes `from..=to` and the length of the whole file.
    fn fetch(&self, from: u64, to: u64) -> io::Result<(u64, Bytes)> {
        let request = self.http.get(&self.url).header(RANGE, format!("bytes={from}-{to}"));
        self.handle.block_on(async {
            let response = request.send().await.map_err(io::Error::other)?;
            let range = response.headers().get(CONTENT_RANGE).and_then(|value| value.to_str().ok());
            let length = range.and_then(|range| range.rsplit('/').next()?.parse().ok());
            match length {
                Some(length) if response.status() == StatusCode::PARTIAL_CONTENT => {
                    Ok((length, response.bytes().await.map_err(io::Error::other)?))
                }
                _ => Err(io::Error::other("the server does not answer ranges")),
            }
        })
    }

    fn block(&mut self, number: u64) -> io::Result<Bytes> {
        if let Some(block) = self.blocks.get(&number) {
            return Ok(block.clone());
        }
        if self.blocks.len() >= MAX_BLOCKS {
            return Err(io::Error::other("the archive's list of files is too long"));
        }
        let from = number * BLOCK;
        let (_, block) = self.fetch(from, (from + BLOCK).min(self.length) - 1)?;
        self.blocks.insert(number, block.clone());
        Ok(block)
    }
}

impl Read for Remote {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.position >= self.length || buffer.is_empty() {
            return Ok(0);
        }
        let block = self.block(self.position / BLOCK)?;
        let at = usize::try_from(self.position % BLOCK).unwrap_or(usize::MAX);
        let rest = block.get(at..).filter(|rest| !rest.is_empty()).ok_or(io::ErrorKind::UnexpectedEof)?;
        let count = rest.len().min(buffer.len());
        buffer[..count].copy_from_slice(&rest[..count]);
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for Remote {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let target = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.length.checked_add_signed(by),
            SeekFrom::Current(by) => self.position.checked_add_signed(by),
        };
        self.position = target.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use wiremock::{Mock, MockServer, Request, ResponseTemplate};
    use zip::write::SimpleFileOptions;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn an_index_is_read_without_the_rest_of_the_archive() {
        let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let jars: Vec<_> = (0..12).map(|number| format!("overrides/mods/{number}.jar")).collect();
        for jar in &jars {
            zip.start_file(jar.as_str(), stored).unwrap();
            zip.write_all(&vec![7; 1 << 20]).unwrap();
        }
        zip.start_file("manifest.json", stored).unwrap();
        zip.write_all(b"{}").unwrap();
        let content = zip.finish().unwrap().into_inner();

        let server = MockServer::start().await;
        let served = content.clone();
        let answer = move |request: &Request| {
            let range = request.headers.get("range").unwrap().to_str().unwrap().trim_start_matches("bytes=").to_owned();
            let (from, to) = range.split_once('-').unwrap();
            let (from, to): (usize, usize) = (from.parse().unwrap(), to.parse().unwrap());
            ResponseTemplate::new(206)
                .insert_header("content-range", format!("bytes {from}-{to}/{}", served.len()))
                .set_body_bytes(&served[from..=to])
        };
        Mock::given(wiremock::matchers::any()).respond_with(answer).mount(&server).await;

        let listing = ArchiveReader::with(|_| true).read(&server.uri(), "manifest.json").await.unwrap();
        assert_eq!(listing.entries.len(), jars.len() + 1);
        assert!(jars.iter().all(|jar| listing.entries.contains(jar)));
        assert_eq!(listing.text.as_deref(), Some("{}"));
        let asked = server.received_requests().await.unwrap().len();
        assert!(asked <= 5, "{asked} requests for a 12 MiB archive");
        assert!(ArchiveReader::new().read(&server.uri(), "manifest.json").await.is_err());
    }
}
