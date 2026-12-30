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
use crate::types::MenuItem;
use std::sync::OnceLock;

use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
enum Route {
    #[layout(MainNavbar)]
    #[route("/")]
    Home {},
    #[route("/logout")]
    Logout {},
    #[route("/auth/login?:callback")]
    Login { callback: String },
    #[route("/auth/register")]
    RegisterUser {},
    #[route("/auth/activation/:token")]
    ActivateUser { token: String },
    #[route("/auth/reset-password")]
    ResetPassword {},
    #[route("/auth/reset-password-callback/:token")]
    ResetPasswordCallback { token: String },
    #[end_layout]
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

pub static ADMIN_MENU_ITEMS: OnceLock<Vec<MenuItem>> = OnceLock::new();
pub static MAIN_MENU_ITEMS: OnceLock<Vec<MenuItem>> = OnceLock::new();
fn main() {
    #[cfg(not(feature = "server"))]
    dioxus::launch(App);
    MAIN_MENU_ITEMS.get_or_init(|| {
        vec![
            MenuItem {
                name: "خانه".to_string(),
                href: Some("/".to_string()),
                children: None,
            },
            MenuItem {
                name: "محصولات".to_string(),
                href: None,
                children: Some(vec![MenuItem {
                    name: "مواد شیمیایی".to_string(),
                    href: None,
                    children: Some(vec![MenuItem {
                        name: "مواد نانو".to_string(),
                        href: Some("/products".to_string()),
                        children: None,
                    }]),
                }]),
            },
            MenuItem {
                name: "خدمات".to_string(),
                href: None,
                children: Some(vec![MenuItem {
                    name: "آنالیز".to_string(),
                    href: Some("/products".to_string()),
                    children: None,
                }]),
            },
            MenuItem {
                name: "درباره ما".to_string(),
                href: Some("/about_us".to_string()),
                children: None,
            },
            MenuItem {
                name: "تماس باما".to_string(),
                href: Some("/contact_us".to_string()),
                children: None,
            },
        ]
    });

    ADMIN_MENU_ITEMS.get_or_init(|| {
        vec![
            MenuItem {
                name: "خانه".to_string(),
                href: Some("/admin".to_string()),
                children: None,
            },
            MenuItem {
                name: "طبقه بندی".to_string(),
                href: Some("/admin/categories".to_string()),
                children: None,
            },
            MenuItem {
                name: "فایلها".to_string(),
                href: Some("/admin/files".to_string()),
                children: None,
            },
            MenuItem {
                name: "محصولات".to_string(),
                href: Some("/admin/products".to_string()),
                children: None,
            },
            MenuItem {
                name: "پارامترها".to_string(),
                href: None,
                children: Some(vec![MenuItem {
                    name: "پارامترها".to_string(),
                    href: Some("/admin/parameters".to_string()),
                    children: None,
                }]),
            },
        ]
    });

    #[cfg(feature = "server")]
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    #[cfg(feature = "server")]
    dioxus::serve(move || async move {
        use crate::database::get_db;
        use tower_sessions::{cookie::time::Duration, Expiry, SessionManagerLayer};
        use tower_sessions_sqlx_store::PostgresStore;

        let db = get_db().await;
        let postgres_store = PostgresStore::new(db.to_owned());
        postgres_store.migrate().await?;

        let session_layer = SessionManagerLayer::new(postgres_store)
            .with_http_only(true)
            .with_secure(!cfg!(debug_assertions))
            .with_expiry(Expiry::OnInactivity(Duration::days(30)));
        Ok(dioxus::server::router(App).layer(session_layer))
    })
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
