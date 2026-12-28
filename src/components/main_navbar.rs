use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn MainNavbar() -> Element {
    rsx! {
        div { class: "mt-10 w-[90vw] mx-auto", Outlet::<Route> {} }
    }
}
