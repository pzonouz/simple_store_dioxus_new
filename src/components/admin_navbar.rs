use dioxus::prelude::*;

use crate::{backend::me, components::MobileMenu, types::MenuItem, Route};

#[component]
pub fn AdminNavbar() -> Element {
    let user = use_server_future(me)?;
    let navigator = use_navigator();
    match &*user.read() {
        Some(v) => match v {
            Ok(v) => {
                if v.is_none() {
                    navigator.push("/auth/login?callback=/admin");
                }
            }
            Err(_) => {
                navigator.push("/auth/login?callback=/admin");
            }
        },
        None => {
            navigator.push("/auth/login?callback=/admin");
        }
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
            MobileMenu { menu_items }
            div { class: "flex-1",
                a { class: "btn btn-ghost text-xl", "daisyUI" }
            }
            div { class: "flex-none",
                button { class: "btn btn-square btn-ghost",
                    svg {
                        class: "inline-block h-5 w-5 stroke-current",
                        fill: "none",
                        view_box: "0 0 24 24",
                        xmlns: "http://www.w3.org/2000/svg",
                        path {
                            d: "M5 12h.01M12 12h.01M19 12h.01M6 12a1 1 0 11-2 0 1 1 0 012 0zm7 0a1 1 0 11-2 0 1 1 0 012 0zm7 0a1 1 0 11-2 0 1 1 0 012 0z",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            stroke_width: "2",
                        }
                    }
                }
            }
        }
        div { class: "mt-10 w-[90vw] mx-auto", Outlet::<Route> {} }
    }
}
