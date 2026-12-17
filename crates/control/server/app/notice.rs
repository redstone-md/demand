use voltrs::prelude::*;

/// What a form shows after an action that does not redirect.
#[model]
pub struct Notice {
    pub message: String,
}
