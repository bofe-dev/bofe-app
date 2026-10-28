use std::fmt::Display;

use leptos::attr::IntoAttributeValue;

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

#[derive(Clone, Copy, Default, PartialEq)]
pub enum InputType {
    Date,
    Email,
    Password,
    #[default]
    Text,
}

impl IntoAttributeValue for InputType {
    type Output = &'static str;

    fn into_attribute_value(self) -> Self::Output {
        match self {
            InputType::Date => "date",
            InputType::Email => "email",
            InputType::Password => "password",
            InputType::Text => "text",
        }
    }
}
