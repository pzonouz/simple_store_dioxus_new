use dioxus::{document::eval, prelude::*};

use crate::backend::delete_category;

#[component]
pub fn TableActions(id: String, route: String, on_submit: EventHandler) -> Element {
    let id_model = id.clone();
    rsx! {
        div { class: "flex gap-2 items-center gap-4",
            Link {
                to: format!("/admin/categories/{}", id),
                class: "icon-[material-symbols--edit] text-2xl cursor-pointer text-primary",
            }
            span {
                class: "icon-[material-symbols--delete-rounded] text-2xl cursor-pointer text-error",
                onclick: move |_| {
                    let command = &format!(
                        "document.getElementById('modal-{}').showModal();",
                        id_model,
                    )
                        .to_string();
                    eval(command);
                },
            }
        }

        dialog { class: "modal", id: "modal-{id}",
            div { class: "modal-box",
                div { class: "text-lg", "آیا حذف شود؟" }
                form {
                    method: "dialog",
                    class: "flex flex-row gap-2 mt-10 my-4 w-full items-center justify-around",
                    div {
                        class: "btn btn-error",
                        onclick: move |_| {
                            let id = id.clone();
                            async move {
                                match delete_category(id).await {
                                    Ok(_) => on_submit.call(()),
                                    Err(err) => {}
                                }
                            }
                        },
                        "بله"
                    }
                    button { class: "btn btn-natural", "خیر" }
                }
            }
        }
    }
}
