use crate::types::MenuItem;
use dioxus::prelude::*;

#[component]
pub fn RecursiveMobileMenu(menu_item: MenuItem, level: u32) -> Element {
    rsx! {
        match menu_item.children {
            Some(items) => rsx! {
                li {
                    onclick: |evt| {
                        evt.stop_propagation();
                    },
                    details { "name": "mobile-menu-{level}", open: "false",
                        summary { class: "hover:bg-primary hover:text-white rounded-md", {menu_item.name.clone()} }
                        ul {
                            for c in items.iter() {
                                RecursiveMobileMenu { menu_item: c.clone(), level: level + 1 }
                            }
                        }
                    }
                }
            },
            None => rsx! {
                li { class: "hover:bg-primary hover:text-white rounded-md",
                    a { href: {menu_item.href.unwrap()}, {menu_item.name.clone()} }
                }
            },
        }
    }
}
