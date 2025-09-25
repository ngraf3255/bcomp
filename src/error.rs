#[derive(Debug)]
pub enum BcompError {
    ParseError(String),
}

impl std::fmt::Display for BcompError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Generic error occurred")
    }
}

impl std::error::Error for BcompError {}
