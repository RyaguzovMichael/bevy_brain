#[derive(Debug)]
pub enum BrainError {
    StorageNotFound(usize, &'static str),
}

impl std::fmt::Display for BrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StorageNotFound(brain_id, brain_spec) => write!(
                f,
                "Brain not found in storage with spec: '{brain_spec}' for ID: '{brain_id}'"
            ),
        }
    }
}

impl std::error::Error for BrainError {}
