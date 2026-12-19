mod backend;
mod components;
#[cfg(feature = "server")]
mod db;
mod pages;
mod types;
use crate::components::toast::ToastProvider;
use crate::components::*;
use crate::pages::*;

use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/")]
    HomePage {},
    #[layout(AdminNavbar)]
    #[route("/admin")]
    AdminPage {},
    #[route("/admin/categories")]
    AdminCategoriesPage{},
    #[route("/admin/categories/:id")]
    AdminCategoriesEditPage{id:String}
    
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
                document::Link { rel: "icon", href: FAVICON }
                document::Link { rel: "stylesheet", href: MAIN_CSS }
                document::Link { rel: "stylesheet", href: TAILWIND_CSS }
                document::Link { rel: "stylesheet", href: THEME }
                Router::<Route> {}
            }
        }
    }
}
