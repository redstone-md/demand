//! Counting what links carry, for the bridge machine's heartbeat and for choosing the least-loaded link.

use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// Totals over every link of this bridge since the agent started.
#[derive(Default)]
pub struct Traffic {
    pub streams: AtomicUsize,
    pub sent: AtomicU64,
    pub received: AtomicU64,
}

/// A stream on a link that counts its bytes, and counts as open on its link and in the totals until dropped.
pub struct Metered<S> {
    inner: S,
    traffic: Arc<Traffic>,
    /// The open streams of the link this one belongs to.
    on_link: Arc<AtomicUsize>,
}

impl<S> Metered<S> {
    pub fn new(inner: S, traffic: Arc<Traffic>, on_link: Arc<AtomicUsize>) -> Self {
        traffic.streams.fetch_add(1, Ordering::Relaxed);
        on_link.fetch_add(1, Ordering::Relaxed);
        Self { inner, traffic, on_link }
    }
}

impl<S> Drop for Metered<S> {
    fn drop(&mut self) {
        self.traffic.streams.fetch_sub(1, Ordering::Relaxed);
        self.on_link.fetch_sub(1, Ordering::Relaxed);
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Metered<S> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let before = buf.filled().len();
        let polled = Pin::new(&mut self.inner).poll_read(cx, buf);
        let read = buf.filled().len().saturating_sub(before);
        self.traffic.received.fetch_add(read as u64, Ordering::Relaxed);
        polled
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Metered<S> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        let polled = Pin::new(&mut self.inner).poll_write(cx, buf);
        if let Poll::Ready(Ok(written)) = &polled {
            self.traffic.sent.fetch_add(*written as u64, Ordering::Relaxed);
        }
        polled
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}
