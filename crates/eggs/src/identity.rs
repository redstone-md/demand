//! Stable identity for eggs exported without a UUID, so overlays keep matching across updates.

use uuid::Uuid;

/// Namespace of identities derived from name and author.
const NAMESPACE: Uuid = Uuid::from_u128(0x4f0c_6b8e_2d1a_5c3e_9a7b_1e2f_3d4c_5b6a);

/// The egg's UUID if it has a valid one; otherwise a v5 UUID of its update URL, or of name and author.
pub fn resolve(uuid: Option<&str>, update_url: Option<&str>, name: &str, author: &str) -> Uuid {
    if let Some(id) = uuid.and_then(|text| Uuid::parse_str(text.trim()).ok()) {
        return id;
    }
    match update_url.map(str::trim).filter(|url| !url.is_empty()) {
        Some(url) => Uuid::new_v5(&Uuid::NAMESPACE_URL, url.as_bytes()),
        None => Uuid::new_v5(&NAMESPACE, format!("{name}\n{author}").as_bytes()),
    }
}
