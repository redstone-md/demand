use voltrs::Error;

/// Why an OAuth request was refused, with the error code the standard gives it.
#[derive(Debug)]
pub enum Refusal {
    Invalid(&'static str, &'static str),
    Failed(Error),
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}
