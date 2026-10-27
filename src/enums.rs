use std::fmt::Display;

#[derive(Clone)]
pub enum AlertType {
    Error,
    Info,
    Success,
    Warning,
}

impl Display for AlertType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertType::Error => write!(f, "error"),
            AlertType::Info => write!(f, "info"),
            AlertType::Success => write!(f, "success"),
            AlertType::Warning => write!(f, "warning"),
        }
    }
}
