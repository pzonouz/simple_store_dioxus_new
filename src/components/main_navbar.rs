use dioxus::prelude::*;

use crate::{components::MainMenu, Route, MAIN_MENU_ITEMS};

#[component]
pub fn MainNavbar() -> Element {
    let menu_items = MAIN_MENU_ITEMS.get().unwrap().clone();
    rsx! {
        div { class: "flex flex-col gap-2 px-16 mt-6", id: "main_navbar",
            div { class: "flex gap-2 items-center", id: "main_navbar_top",
                img { src: "/images/logo.webp", class: "w-18" }
                div { id: "search_bar", class: "",
                    label { class: "input h-16",
                        span { class: "icon-[material-symbols--search] text-4xl" }
                        input { class: "input outline-none" }
                    }
                }
            }
            MainMenu { menu_items }
        }
        Outlet::<Route> {}
    }
}
