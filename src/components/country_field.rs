use leptos::prelude::*;
use strum::IntoEnumIterator;

use crate::components::SelectField;
use crate::graphql::enums::CountryCode;

#[component]
pub fn CountryField(
    #[prop(optional)] required: bool,
    #[prop(into, optional_no_strip)] value: Signal<Option<CountryCode>>,
) -> impl IntoView {
    view! {
        <SelectField id="country_code" label="Country" required=required>
            <For each=move || CountryCode::iter() key=|country| country.clone() let(country)>
                <option value=country.clone() selected=move || value.get() == Some(country.clone())>
                    {country.name()}
                </option>
            </For>
        </SelectField>
    }
}
