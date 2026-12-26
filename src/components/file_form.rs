use std::{collections::HashMap, time::Duration};

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};
use validator::Validate;

use crate::{
    backend::{create_file, edit_file},
    components::{flat_validation_errors, translate_error_to_persian},
    types::{FileType, FileUpload},
};

#[component]
pub fn FileForm(on_submit: EventHandler, file: Option<FileType>) -> Element {
    let toast_api = use_toast();
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    let unwraped_file = file.clone().unwrap_or_default();
    let is_edit = file.is_some();
    rsx! {
        form {
            class: "p-4 grid grid-cols-2 gap-2",
            onsubmit: move |evt: FormEvent| async move {
                evt.prevent_default();
                let values: FileUpload = evt.parsed_values().unwrap();
                match values.validate() {
                    Ok(_) => {
                        if is_edit {
                            match edit_file(values, unwraped_file.id).await {
                                Ok(_) => {
                                    on_submit.call(());
                                    errors.clear();
                                    toast_api
                                        .success(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(
                                                    "با موفقیت انجام شد".to_string(),
                                                )
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                                Err(err) => {
                                    let err = translate_error_to_persian(err);
                                    toast_api
                                        .error(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(err.to_string())
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                            }
                        } else {
                            match create_file(evt.into()).await {
                                Ok(_) => {
                                    on_submit.call(());
                                    errors.clear();
                                    toast_api
                                        .success(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(
                                                    "با موفقیت انجام شد".to_string(),
                                                )
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                                Err(err) => {
                                    let err = translate_error_to_persian(err);
                                    toast_api
                                        .error(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(err.to_string())
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                            }
                        };
                    }
                    Err(err) => {
                        errors.set(flat_validation_errors(err));
                    }
                };
            },
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "نام فایل" }
                input {
                    class: "input",
                    r#type: "text",
                    class: "w-full",
                    name: "name",
                    initial_value: unwraped_file.name,
                    class: if errors().get("name").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("name") {
                    for e in errs.iter() {
                        p { class: "label text-error -mt-1", "{e}" }
                    }
                }

            }
            if !is_edit {

                fieldset { class: "fieldset w-full",
                    legend { class: "fieldset-legend", "فایل" }
                    input {
                        class: "file-input",
                        r#type: "file",
                        class: "w-full",
                        name: "file",
                    }
                    if false {
                        p { class: "label", "Optional" }
                    }
                }
            }
            button { class: "btn btn-primary", r#type: "submit", "ثبت" }
        }
    }
}
