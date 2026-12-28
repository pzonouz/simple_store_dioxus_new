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
use tower_sessions::SessionManagerLayer;
use tower_sessions_cookie_store::CookieSessionConfig;
use tower_sessions_cookie_store::CookieSessionManagerLayer;
use tower_sessions_cookie_store::Key;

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
    #[cfg(not(feature = "server"))]
    dioxus::launch(App);

    #[cfg(feature = "server")]
    dioxus::serve(|| async {
        let key = Key::generate();
        let config = CookieSessionConfig::default().with_http_only(true);
        Ok(dioxus::server::router(App)
            .layer(CookieSessionManagerLayer::signed(key).with_config(config)))
    });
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
