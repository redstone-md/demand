//! Uploads that arrive in parts.

use std::io::Write;

use cap_std::fs::{Dir, OpenOptions};
use demand_protocol::v1::{AppendFile, file_reply};

use super::site::Site;
use crate::servers::browse::{MAX_WRITE, Outcome, explain, refuse_link};

/// Adds one part. The offset says where it belongs, so a part sent twice or out of turn changes nothing.
pub fn append(dir: &Dir, request: &AppendFile) -> Outcome {
    let (site, path) = (Site { dir }, request.path.as_str());
    let relative = site.entry(path)?;
    if request.content.len() > MAX_WRITE {
        return Err(format!("{path} is too large"));
    }
    refuse_link(dir, &relative, path)?;
    let failed = |error| explain(path, error);
    let mut file = if request.offset == 0 {
        site.make_parents(&relative)?;
        site.clear(&relative).map_err(failed)?;
        site.make_file(&relative).map_err(failed)?
    } else {
        dir.open_with(&relative, OpenOptions::new().append(true)).map_err(failed)?.into_std()
    };
    let meta = file.metadata().map_err(failed)?;
    if !meta.is_file() || meta.len() != request.offset {
        return Err("The upload lost its place; start it again.".into());
    }
    if let Err(error) = file.write_all(&request.content) {
        // Back to a whole number of parts, so the same part can be sent again.
        let _ = file.set_len(request.offset);
        return Err(explain(path, error));
    }
    Ok(file_reply::Result::Done(true))
}
