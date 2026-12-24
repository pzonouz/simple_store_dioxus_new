use std::collections::HashMap;

use dioxus::prelude::*;
use validator::Validate;

use crate::{backend::upload, components::product_form::flat_validation_errors, types::FileCreate};

#[component]
pub fn FileForm() -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    rsx! {
        form {
            class: "p-4 grid grid-cols-2 gap-2",
            onsubmit: move |evt| async move {
                evt.prevent_default();
                let values: FileCreate = evt.parsed_values().unwrap();
                match values.validate() {
                    Ok(_) => {
                        let _ = upload(evt.into()).await;
                    }
                    Err(err) => errors.set(flat_validation_errors(err)),
                }
            },
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "نام فایل" }
                input {
                    class: "input",
                    r#type: "text",
                    class: "w-full",
                    name: "name",
                    class: if errors().get("name").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("name") {
                    for e in errs.iter() {
                        p { class: "label text-error -mt-1", "{e}" }
                    }
                }

            }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "فایل" }
                input { class: "file-input", r#type: "file", class: "w-full" }
                if false {
                    p { class: "label", "Optional" }
                }
            }
            input {
                hidden: true,
                r#type: "text",
                name: "url",
                initial_value: "22",
            }
            button { class: "btn btn-primary", r#type: "submit", "ثبت" }
        }
    }
}
