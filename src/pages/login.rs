use std::{collections::HashMap, time::Duration};

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};
use serde::Deserialize;
use validator::Validate;

use crate::{backend::login_user, components::flat_validation_errors};

#[derive(Validate, Deserialize)]
pub struct LoginForm {
    #[validate(length(min = 1, message = "ایمیل را وارد کنید"))]
    email: String,
    #[validate(length(min = 1, message = "پسورد را وارد کنید"))]
    password: String,
}

#[derive(Props, Clone, PartialEq)]
pub struct LoginProps {
    pub callback: String,
}
#[component]
pub fn Login(props: LoginProps) -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    let toast_api = use_toast();
    let navigator = use_navigator();
    let callback = props.callback;
    rsx! {
        form {
            class: " max-w-xl w-full mx-auto mt-20",
            onsubmit: move |evt: FormEvent| {
                evt.prevent_default();
                let callback = callback.clone();
                async move {
                    let values: LoginForm = evt.parsed_values().unwrap();
                    match values.validate() {
                        Ok(_) => {
                            errors.clear();
                            match login_user(values.email, values.password).await {
                                Ok(_) => {
                                    toast_api
                                        .success(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description("با موفقیت انجام شد")
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                    if !callback.is_empty() {
                                        navigator.push(callback);
                                    } else {
                                        navigator.push("/profile");

                                    }
                                }
                                Err(_) => {
                                    toast_api
                                        .error(
                                            "".to_string(),
                                            ToastOptions::new()
                                                .description(
                                                    "نام کاربری و پسورد مطابقت ندارد",
                                                )
                                                .permanent(false)
                                                .duration(Duration::from_secs(5)),
                                        );
                                }
                            }
                        }
                        Err(err) =>
                            errors.set(flat_validation_errors(err))
                    }
                }
            },
            p { class: "text-center text-2xl font-bold", "ورود" }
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
            div { class: "py-3",
                Link { class: "text-sky-600", to: "/auth/register", "ثبت نام" }
            }
            button { class: "btn btn-primary w-full", r#type: "submit", "ثبت" }
        }
    }
}
