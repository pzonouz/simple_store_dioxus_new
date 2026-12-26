use std::time::Duration;

use crate::{
    backend::get_file,
    components::{FileForm, Loading},
};
use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

#[component]
pub fn AdminFilesEdit(id: String) -> Element {
    let nav = navigator();
    let toast_api = use_toast();
    let file = use_resource(move || {
        let id = id.clone();
        async move { get_file(id).await }
    });
    rsx! {
        div { class: "my-6 text-center font-bold", "ویرایش فایل" }
        match &*file.read() {
            Some(Ok(f)) => {
                rsx! {
                    FileForm {
                        on_submit: move || {
                            toast_api
                                .success(
                                    String::from(""),
                                    ToastOptions::new()
                                        .duration(Duration::from_secs(5))
                                        .description("با موفقیت انجام شد")
                                        .permanent(false),
                                );
                            nav.push("/admin/files");
                        },
                        file: f.clone(),
                    }
                }
            }
            Some(Err(_)) => {
                rsx! {
                    div { "مشکلی در دریافت فایل پیش آمده است" }
                }
            }
            None => {
                rsx! {
                    Loading {}
                }
            }
        }
    }
}
