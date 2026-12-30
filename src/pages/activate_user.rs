use dioxus::prelude::*;

use crate::{
    backend::activate_user,
    components::{translate_error_to_persian, Loading},
};

#[component]
pub fn ActivateUser(token: String) -> Element {
    let activate_user: Resource<std::prelude::v1::Result<(), dioxus::CapturedError>> =
        use_resource(move || {
            let value = token.clone();
            async move { activate_user(value).await }
        });
    rsx! {
        match &*activate_user.read_unchecked() {
            Some(Ok(_)) => {
                rsx! {
                    div { class: "w-[90%] mx-auto mt-24 flex flex-col items-center",
                        p { class: "w-full text-center", "فعالسازی با موفقیت صورت گرفت" }
                        Link { to: "/auth/login", class: "btn btn-primary max-w-lg", "ورود" }
                    }
                }
            }
            Some(Err(err)) => {
                let error = translate_error_to_persian(err.clone());
                rsx! {
                    div { class: "w-[90%] mx-auto mt-24",
                        p { class: "text-error", "{error}" }
                    }
                }
            }
            None => rsx! {
                Loading {}
            },
        }
    }
}
