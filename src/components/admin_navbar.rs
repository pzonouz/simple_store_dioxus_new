use dioxus::prelude::*;

use crate::{backend::me, components::MobileMenu, types::MenuItem, Route};

#[component]
pub fn AdminNavbar() -> Element {
    let user = use_server_future(me)?;
    let navigator = use_navigator();

    let is_authorized = match &*user.read() {
        Some(Ok(Some(v))) => v.is_admin,
        _ => false,
    };

    // Redirect as a proper side effect (not during render)
    use_effect(move || {
        if !is_authorized {
            navigator.push("/auth/login?callback=/admin");
        }
    });

    // Gate rendering: show spinner while checking / unauthorized
    if !is_authorized {
        return rsx! {
            div { class: "flex items-center justify-center min-h-screen",
                span { class: "loading loading-spinner loading-lg" }
            }
        };
    }

    let menu_items = vec![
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
    ];

    rsx! {
        div { class: "navbar bg-base-100 shadow-sm",
            div { class: "flex-none" }
            MobileMenu { menu_items, user: user().unwrap().unwrap() }
            div { class: "flex-1",
                Link { to: "/admin", class: "btn btn-ghost text-xl", "ادمین" }
            }
            div { class: "flex-none" }
        }
        div { class: "mt-10 w-[90vw] mx-auto", Outlet::<Route> {} }
    }
}
