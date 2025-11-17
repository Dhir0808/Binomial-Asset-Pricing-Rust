mod app;
mod components;
mod api;

use leptos::*;
use wasm_bindgen::prelude::*;

pub use app::App;

#[wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Debug).expect("error initializing logger");
    
    leptos::mount_to_body(|| view! { <App /> });
}
