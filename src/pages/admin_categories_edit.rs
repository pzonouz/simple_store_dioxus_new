use std::time::Duration;

use crate::components::CategoryForm;
use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

#[component]
pub fn AdminCategoriesEdit(id: String) -> Element {
    let nav = navigator();
    let toast_api = use_toast();
    rsx! {
        div { class: "my-6 text-center font-bold", "ویرایش دسته بندی" }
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
            id,
        }
    }
}
