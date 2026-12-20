//! A drive backend whose access token changes while a job runs. Drive tokens last about an hour, and a
//! large first backup can take longer: the control plane sends fresh tokens during the job, and the backend
//! reopens OpenDAL with the newest one before its next request. The refresh token never leaves the control
//! plane.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use anyhow::Result;
use bytes::Bytes;
use rustic_core::{FileType, Id, ReadBackend, RusticResult, WriteBackend};

use crate::Location;

/// The newest access token of a job; clones share it.
#[derive(Clone, Default)]
pub struct SharedToken(Arc<RwLock<String>>);

impl SharedToken {
    pub fn new(token: String) -> Self {
        Self(Arc::new(RwLock::new(token)))
    }

    /// Replaces the token; requests that already started finish with the old one.
    pub fn set(&self, token: String) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = token;
    }

    pub fn get(&self) -> String {
        self.0.read().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// A [`Location::Drive`] backend that follows a [`SharedToken`].
pub struct TokenBackend {
    location: Location,
    token: SharedToken,
    current: Mutex<(String, Arc<dyn WriteBackend>)>,
}

impl TokenBackend {
    /// Opens the drive with the token `location` carries, then follows `token`.
    pub fn new(location: Location, token: SharedToken) -> Result<Self> {
        let first = location.backend()?;
        let Location::Drive { access_token, .. } = &location else { anyhow::bail!("only drives take new tokens") };
        let current = Mutex::new((access_token.clone(), first));
        Ok(Self { location, token, current })
    }

    /// The backend for the newest token. If it cannot open, the previous one stays: a request with an
    /// expired token fails with the provider's own message.
    fn inner(&self) -> Arc<dyn WriteBackend> {
        let token = self.token.get();
        let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        if !token.is_empty() && token != current.0 {
            let Location::Drive { service, root, .. } = &self.location else { unreachable!("checked in new") };
            let location =
                Location::Drive { service: service.clone(), root: root.clone(), access_token: token.clone() };
            if let Ok(backend) = location.backend() {
                *current = (token, backend);
            }
        }
        current.1.clone()
    }
}

impl ReadBackend for TokenBackend {
    fn location(&self) -> String {
        self.inner().location()
    }

    fn list_with_size(&self, tpe: FileType) -> RusticResult<Vec<(Id, u32)>> {
        self.inner().list_with_size(tpe)
    }

    fn read_full(&self, tpe: FileType, id: &Id) -> RusticResult<Bytes> {
        self.inner().read_full(tpe, id)
    }

    fn read_partial(&self, tpe: FileType, id: &Id, cacheable: bool, offset: u32, length: u32) -> RusticResult<Bytes> {
        self.inner().read_partial(tpe, id, cacheable, offset, length)
    }

    fn warmup_path(&self, tpe: FileType, id: &Id) -> String {
        self.inner().warmup_path(tpe, id)
    }
}

impl WriteBackend for TokenBackend {
    fn create(&self) -> RusticResult<()> {
        self.inner().create()
    }

    fn write_bytes(
        &self,
        tpe: FileType,
        id: &Id,
        cacheable: bool,
        content: rustic_core::BytesList,
    ) -> RusticResult<()> {
        self.inner().write_bytes(tpe, id, cacheable, content)
    }

    fn remove(&self, tpe: FileType, id: &Id, cacheable: bool) -> RusticResult<()> {
        self.inner().remove(tpe, id, cacheable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(token: &str) -> Location {
        Location::Drive { service: "gdrive".into(), root: "/demand/srv".into(), access_token: token.into() }
    }

    #[test]
    fn follows_the_newest_token() {
        let token = SharedToken::new("first".into());
        let backend = TokenBackend::new(drive("first"), token.clone()).unwrap();
        let before = backend.inner();
        assert!(Arc::ptr_eq(&before, &backend.inner()), "an unchanged token keeps the open backend");
        token.set("second".into());
        assert!(!Arc::ptr_eq(&before, &backend.inner()), "a new token reopens the drive");
        assert_eq!(backend.current.lock().unwrap().0, "second");
    }
}
