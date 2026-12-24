use std::time::Duration;

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

use crate::{
    backend::{delete_category, get_categories},
    components::{CategoryForm, Collapsible, DataTable, DeleteFuture, Loading, TableActions},
    types::Category,
};

#[component]
pub fn AdminCategories() -> Element {
    let mut categories = use_resource(move || async move { get_categories().await });
    let toast_api = use_toast();
    rsx! {
        div { class: "",
            div { class: "text-center text-2xl my-2", "طبقه بندی ها" }
            Collapsible {
                CategoryForm {
                    on_submit: move |_| {
                        toast_api
                            .success(
                                "با موفقیت انجام شد".to_string(),
                                ToastOptions::new().duration(Duration::from_secs(5)).permanent(false),
                            );
                        categories.restart();
                    },
                }
            }

            div { class: "mt-8",
                match &*categories.read() {
                    Some(Ok(items)) => {
                        if items.is_empty() {
                            rsx! { "دسته بندی برای نمایش وجود ندارد" }
                        } else {
                            rsx! {
                                DataTable {
                                    items: items.clone(),
                                    headers: vec!["نام", "والد"],
                                    render_row: move |cat: Category| {
                                        rsx! {
                                            tr {
                                                td {}
                                                td { "{cat.name}" }
                                                td { {cat.parent_name.unwrap_or_else(|| "-".to_string())} }
                                                td {
                                                    TableActions {
                                                        delete_action: Callback::new(move |id: String| -> DeleteFuture {
                                                            Box::pin(async move {
                                                                delete_category(id).await?;
                                                                Ok(())
                                                            })
                                                        }),
                                                        id: cat.id,
                                                        route: "categories",
                                                        on_submit: move || {
                                                            toast_api
                                                                .success(
                                                                    "با موفقیت انجام شد".to_string(),
                                                                    ToastOptions::new().duration(Duration::from_secs(5)).permanent(false),
                                                                );
                                                            categories.restart();
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                    Some(Err(_)) => rsx! {
                        div { "مشکلی در دریافت دسته بندی ها پیش آمده است" }
                    },
                    None => rsx! {
                        Loading {}
                    },
                }
            }
        }
    }
}
