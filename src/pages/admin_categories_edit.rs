use crate::components::CategoryForm;
use dioxus::logger::tracing;
use dioxus::prelude::*;

#[component]
pub fn AdminCategoriesEditPage(id: String) -> Element {
    rsx! {
        div { class: "my-6 text-center font-bold", "ویرایش دسته بندی" }
        CategoryForm { on_submit: |_| { tracing::info!("نتتت") }, id }
    }
}
