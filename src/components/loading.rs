use dioxus::prelude::*;

#[component]
pub fn Loading() -> Element {
    rsx! {
        div { class: "w-screeen h-[50dvh] flex items-center justify-center",
            div { class: "loading loading-spinner text-3xl" }
        }
    }
}
