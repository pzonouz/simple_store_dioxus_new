use std::vec;

use dioxus::prelude::*;

use crate::{components::RecursiveMobileMenu, types::MenuItem};

#[component]
pub fn MobileMenu(menu_items: Vec<MenuItem>) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            class: "btn btn-square btn-ghost relative",
            onclick: move |_| {
                open.toggle();
            },
            span { class: "icon-[material-symbols--menu-rounded] text-3xl my-auto" }
        }
        if open() {
            div {
                class: "top-14 fixed w-full h-screen z-10",
                onclick: move |_| {
                    open.toggle();
                },
                ul { class: "menu bg-base-200 rounded-box w-56",
                    for item in menu_items.iter() {
                        RecursiveMobileMenu { menu_item: item.clone() }
                    }
                }
            }
        }
    }
}
