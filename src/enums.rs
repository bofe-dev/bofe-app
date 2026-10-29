use leptos::attr::IntoAttributeValue;

#[derive(strum::Display, Clone)]
#[strum(serialize_all = "lowercase")]
pub enum AlertType {
    Error,
    Info,
    Success,
    Warning,
}

#[derive(strum::Display, Clone, Copy, Default, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum InputType {
    Date,
    Email,
    Password,
    #[default]
    Text,
}

impl IntoAttributeValue for InputType {
    type Output = String;

    fn into_attribute_value(self) -> Self::Output {
        self.to_string()
    }
}
