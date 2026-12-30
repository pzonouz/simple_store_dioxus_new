use std::{collections::HashMap, time::Duration};

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};
use serde::Deserialize;
use validator::Validate;

use crate::{
    backend::reset_password_callback,
    components::{flat_validation_errors, translate_error_to_persian},
};

#[derive(Validate, Deserialize)]
struct ResetPasswordCallBackForm {
    #[validate(length(min = 1, message = "پسورد را وارد کنید"))]
    password: String,
    #[validate(must_match(other = "password", message = "پسوردها یکسان نیستند"))]
    repassword: String,
}
#[component]
pub fn ResetPasswordCallback(token: String) -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    let mut loading = use_signal(|| false);
    let toast_api = use_toast();
    let nav = use_navigator();
    rsx! {
        form {
            class: " max-w-xl w-full mx-auto mt-20",
            onsubmit: move |evt: FormEvent| {
                evt.prevent_default();
                loading.set(true);
                {
                    let value = token.clone();
                    async move {
                        let values: ResetPasswordCallBackForm = evt.parsed_values().unwrap();
                        match values.validate() {
                            Ok(_) => {
                                errors.clear();
                                match reset_password_callback(value, values.password).await {
                                    Ok(_) => {
                                        loading.set(false);
                                        toast_api
                                            .success(
                                                "".to_string(),
                                                ToastOptions::new()
                                                    .description(
                                                        "پسورد با موفقیت تغییر یافت",
                                                    )
                                                    .permanent(false)
                                                    .duration(Duration::from_secs(5)),
                                            );
                                        nav.push("/auth/login");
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
                }
            },
            p { class: "text-center text-2xl font-bold", "بازنشانی پسورد" }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "پسورد" }
                input {
                    class: "input w-full",
                    r#type: "password",
                    name: "password",
                    class: if errors().get("password").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("password") {
                    for e in errs {
                        p { class: "text-error -mt-1", "{e}" }
                    }
                }
            }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "تکرار پسورد" }
                input {
                    class: "input w-full",
                    r#type: "password",
                    name: "repassword",
                    class: if errors().get("repassword").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("repassword") {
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
