use std::collections::HashSet;

use leptos::prelude::*;

#[derive(Clone)]
pub struct Loader(RwSignal<HashSet<usize>>);

impl Loader {
    pub fn is_active(&self) -> bool {
        self.0.with(|units| !units.is_empty())
    }
}

pub fn provide_loader_context() {
    provide_context(Loader(RwSignal::new(HashSet::new())));
}

pub fn use_loader() -> Loader {
    use_context::<Loader>().expect("Loader context not provided")
}
