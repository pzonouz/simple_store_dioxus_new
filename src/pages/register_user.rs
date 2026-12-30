use std::{collections::HashMap, time::Duration};

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};
use serde::Deserialize;
use validator::Validate;

use crate::{
    backend::register_user,
    components::{flat_validation_errors, translate_error_to_persian},
};

#[derive(Validate, Deserialize)]
struct UserCreateForm {
    #[validate(email(message = "ایمیل را به درستی وارد کنید"))]
    email: String,
    #[validate(length(min = 1, message = "پسورد را وارد کنید"))]
    password: String,
    #[validate(must_match(other = "password", message = "پسوردها یکسان نیستند"))]
    repassword: String,
}
#[component]
pub fn RegisterUser() -> Element {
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
                    let values: UserCreateForm = evt.parsed_values().unwrap();
                    match values.validate() {
                        Ok(_) => {
                            errors.clear();
                            match register_user(values.email, values.password).await {
                                Ok(_) => {
                                    loading.set(false);
                                    toast_api
                                        .success(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(
                                                    "ایمیل فعالسازی ارسال شد. قسمت اسپم را حتما چک کنید",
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
            p { class: "text-center text-2xl font-bold", "ثبت نام" }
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
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "پسورد" }
                input {
                    class: "input w-full",
                    r#type: "password",
                    name: "password",
                    class: if errors().get("password").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("password") {
                    for e in errs.iter() {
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
                    for e in errs.iter() {
                        p { class: "text-error -mt-1", "{e}" }
                    }
                }
            }
            div { class: "",
                div { class: "flex flex-row items-start justify-around py-3",
                    Link { class: "text-sky-600", to: "/auth/login", "ورود" }
                    Link { class: "text-sky-600", to: "/auth/reset-password", "فراموشی رمز" }
                }
                button { class: "btn btn-primary w-full", r#type: "submit",
                    if loading() {
                        p { class: "loading loading-spinner" }
                    } else {
                        "ثبت"
                    }
                }
            }
        }
    }
}
