use std::{collections::HashMap, time::Duration};

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};
use serde::Deserialize;
use validator::Validate;

use crate::{
    backend::reset_password,
    components::{flat_validation_errors, translate_error_to_persian},
};

#[derive(Validate, Deserialize)]
struct ResetPasswordForm {
    #[validate(email(message = "ایمیل را به درستی وارد کنید"))]
    email: String,
}
#[component]
pub fn ResetPassword() -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    let mut loading = use_signal(|| false);
    let toast_api = use_toast();
    rsx! {
        form {
            class: " max-w-xl w-full mx-auto mt-20",
            onsubmit: move |evt: FormEvent| {
                evt.prevent_default();
                loading.set(true);
                async move {
                    let values: ResetPasswordForm = evt.parsed_values().unwrap();
                    match values.validate() {
                        Ok(_) => {
                            errors.clear();
                            match reset_password(values.email).await {
                                Ok(_) => {
                                    loading.set(false);
                                    toast_api
                                        .success(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(
                                                    "ایمیل بازنشانی پسورد ارسال شد. قسمت اسپم را چک کنید",
                                                )
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                                Err(err) => {
                                    loading.set(false);
                                    toast_api
                                        .error(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(translate_error_to_persian(err))
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                            }
                        }
                        Err(err) => {
                            errors.set(flat_validation_errors(err));
                            loading.set(false);
                        }
                    }
                }
            },
            p { class: "text-center text-2xl font-bold", "بازنشانی پسورد" }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "ایمیل" }
                input {
                    class: "input w-full",
                    r#type: "text",
                    name: "email",
                    class: if errors().get("email").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("email") {
                    for e in errs {
                        p { class: "text-error -mt-1", "{e}" }
                    }
                }
            }
            div { class: "",
                button { class: "btn btn-primary w-full", r#type: "submit",
                    if loading() {
                        span { class: "loading loading-spinner" }
                    } else {
                        "ثبت"
                    }
                }
            }
        }
    }
}
