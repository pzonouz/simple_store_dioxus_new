use std::vec;

use dioxus::prelude::*;

use crate::{components::RecursiveMobileMenu, types::MenuItem};

#[component]
pub fn MainMenu(menu_items: Vec<MenuItem>) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            class: "btn btn-square btn-ghost relative md:hidden",
            onclick: move |_| {
                open.toggle();
            },
            span { class: "icon-[material-symbols--menu-rounded] text-3xl my-auto" }
        }
        ul { class: "menu md:flex menu-horizontal hidden bg-base-200 rounded-box w-full text-md z-20",
            for item in menu_items.iter() {
                RecursiveMobileMenu { menu_item: item.clone(), level: 0 }
            }
        }
        if open() {
            div {
                class: "top-14 fixed w-full h-screen z-10 md:hidden",
                onclick: move |_| {
                    open.toggle();
                },
                ul { class: "menu bg-base-200 rounded-box",
                    for item in menu_items.iter() {
                        RecursiveMobileMenu { menu_item: item.clone(), level: 0 }
                    }
                }
            }
        }
    }
}
