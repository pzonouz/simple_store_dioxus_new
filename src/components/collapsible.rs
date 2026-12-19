use dioxus::prelude::*;

#[component]
pub fn Collapsible(children: Element) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div {
            class: "relative",
            class: if open() { "border rounded-md border-grey-200 min-h-12" },
            if open() {

            } else {
                button {
                    onclick: move |_| {
                        open.toggle();
                    },
                    class: "btn btn-primary",
                    "افزودن"
                }
            }

            div { class: "flex flex-col",
                if open() {
                    button {
                        onclick: move |_| { open.toggle() },
                        class: "btn btn-primary m-2 self-end ",
                        "بستن"
                    }
                    {children}
                }
            }
        }
    }
}
