use crate::types::MenuItem;
use dioxus::prelude::*;

#[component]
pub fn RecursiveMobileMenu(menu_item: MenuItem) -> Element {
    rsx! {
        match menu_item.children {
            Some(items) => rsx! {
                li {
                    onclick: |evt| {
                        evt.stop_propagation();
                    },
                    details { open: "false",
                        summary { {menu_item.name.clone()} }
                        ul {
                            for c in items.iter() {
                                RecursiveMobileMenu { menu_item: c.clone() }
                            }
                        }
                    }
                }
            },
            None => rsx! {
                li {
                    a { href: {menu_item.href.unwrap()}, {menu_item.name.clone()} }
                }
            },
        }
    }
}
