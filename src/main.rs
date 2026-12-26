#![allow(unreachable_code)]
mod backend;
mod components;
#[cfg(feature = "server")]
mod database;
mod pages;
mod types;
use crate::components::toast::ToastProvider;
use crate::components::*;
use crate::pages::*;

use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
enum Route {
    #[route("/")]
    Home {},
    #[layout(AdminNavbar)]
    #[route("/admin")]
    Admin {},
    #[route("/admin/categories")]
    AdminCategories {},
    #[route("/admin/categories/:id")]
    AdminCategoriesEdit { id: String },
    #[route("/admin/products")]
    AdminProducts {},
    #[route("/admin/products/:id")]
    AdminProductsEdit { id: String },
    #[route("/admin/files")]
    AdminFiles {},
    #[route("/admin/files/:id")]
    AdminFilesEdit { id: String },
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const THEME: Asset = asset!("/assets/dx-components-theme.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        ToastProvider {
            div { dir: "rtl",
                Router::<Route> {}
                document::Link { rel: "icon", href: FAVICON }
                document::Link { rel: "stylesheet", href: MAIN_CSS }
                document::Link { rel: "stylesheet", href: TAILWIND_CSS }
                document::Link { rel: "stylesheet", href: THEME }
            }
        }
    }
}
