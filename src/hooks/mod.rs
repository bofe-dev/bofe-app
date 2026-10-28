mod form_context;
mod toast_context;

use std::collections::HashSet;

use leptos::prelude::*;

pub use form_context::{FormContext, FormContextField, use_form_context};
pub use toast_context::{ToastContext, use_toast_context};

#[derive(Copy, Clone)]
pub struct LoaderContext(RwSignal<HashSet<usize>>);

impl LoaderContext {
    pub fn clear(&self) {
        self.0.write().clear();
    }

    pub fn is_active(&self) -> bool {
        self.0.with(|units| !units.is_empty())
    }

    pub fn start(&self) -> usize {
        loop {
            let unit = self.0.read_untracked().iter().max().unwrap_or(&0) + 1;

            if self.0.write().insert(unit) {
                break unit;
            }
        }
    }

    pub fn stop(&self, unit: usize) {
        self.0.write().remove(&unit);
    }
}

pub fn provide_loader_context() {
    provide_context(LoaderContext(RwSignal::new(HashSet::new())));
}

pub fn use_action_with_loader<F, I, Fut, O>(action_fn: F) -> Action<I, O>
where
    F: Fn(&I) -> Fut + Send + Sync + 'static,
    I: Send + Sync + 'static,
    Fut: Future<Output = O> + Send + 'static,
    O: Send + Sync + 'static,
{
    let loader = use_loader_context();

    Action::new(move |input: &I| {
        let loader_unit = loader.start();
        let future = action_fn(input);
        let loader = loader.clone();

        async move {
            let output = future.await;

            loader.stop(loader_unit);

            output
        }
    })
}

pub fn use_loader_context() -> LoaderContext {
    use_context::<LoaderContext>().expect("Loader context not provided")
}
