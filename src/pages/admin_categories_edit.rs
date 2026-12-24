use std::time::Duration;

use crate::{
    backend::get_category,
    components::{CategoryForm, Loading},
};
use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

#[component]
pub fn AdminCategoriesEdit(id: String) -> Element {
    let nav = navigator();
    let toast_api = use_toast();
    let category = use_resource(move || {
        let id = id.clone();
        async move { get_category(id).await }
    });
    rsx! {
        div { class: "my-6 text-center font-bold", "ویرایش دسته بندی" }
        match &*category.read() {
            Some(Ok(c)) => {
                rsx! {
                    CategoryForm {
                        on_submit: move || {
                            toast_api
                                .success(
                                    String::from(""),
                                    ToastOptions::new()
                                        .duration(Duration::from_secs(5))
                                        .description("با موفقیت انجام شد")
                                        .permanent(false),
                                );
                            nav.push("/admin/categories");
                        },
                        category: c.clone(),
                    }
                }
            }
            Some(Err(_)) => {
                rsx! {
                    div { "مشکلی در دریافت دسته بندی پیش آمده است" }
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
