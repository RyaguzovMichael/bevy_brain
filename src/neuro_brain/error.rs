/// Error loading or saving neuro brain weights.
#[derive(Debug)]
pub enum NeuroBrainError {
    /// Failed to read or write the weights file.
    Io(std::io::Error),
    /// Format error or failure applying a burnpack record.
    Load(String),
    /// Format error or failure applying a burnpack record.
    Save(String),
    /// Invalid builder configuration (zero layer, input, or output size).
    InvalidConfiguration(&'static str),
}

impl std::fmt::Display for NeuroBrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "weights file I/O error: {err}"),
            Self::Load(err) => write!(f, "failed to load weights: {err}"),
            Self::Save(err) => write!(f, "failed to save weights: {err}"),
            Self::InvalidConfiguration(msg) => {
                write!(f, "invalid neuro brain configuration: {msg}")
            }
        }
    }
}

impl std::error::Error for NeuroBrainError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Load(_) | Self::Save(_) | Self::InvalidConfiguration(_) => None,
        }
    }
}

impl From<std::io::Error> for NeuroBrainError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
