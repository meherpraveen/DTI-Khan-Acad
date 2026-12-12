//! The catalog and learner model also run on the host for fast, deterministic tests.
pub mod catalog;
pub mod learner;
pub mod payday;
pub mod plan;

#[cfg(target_arch = "wasm32")]
mod app;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    yew::Renderer::<app::App>::new().render();
}
