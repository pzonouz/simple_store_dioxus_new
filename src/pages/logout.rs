use dioxus::prelude::*;

use crate::backend::logout;

#[component]
pub fn Logout() -> Element {
    let nav = use_navigator();
    rsx! {
        div { class: "flex flex-col items-center mt-24 gap-8",
            p { "آیا خارج میشوید؟" }
            div { class: " w-[60%] flex items-center justify-around",
                div {
                    class: "btn btn-error",
                    onclick: move |_| async move {
                        if logout().await.is_ok() {
                            nav.clone().push("/auth/login");
                        }
                    },
                    "بله"
                }
                div { class: "btn btn-natural", "نه" }
            }
        }
    }
}
