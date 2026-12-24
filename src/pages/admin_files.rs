use std::time::Duration;

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

use crate::{
    backend::{delete_product, get_files},
    components::{Collapsible, DataTable, DeleteFuture, FileForm, Loading, TableActions},
    types::{File, Product},
};

#[component]
pub fn AdminFiles() -> Element {
    let mut files = use_resource(move || async move { get_files().await });
    let toast_api = use_toast();
    rsx! {
        div { class: "",
            div { class: "text-center text-2xl my-2", "فایلها" }
            Collapsible { FileForm {} }

            div { class: "mt-8",
                match &*files.read() {
                    Some(Ok(items)) => {
                        if items.is_empty() {
                            rsx! { "فایلی برای نمایش وجود ندارد" }
                        } else {
                            rsx! {
                                DataTable {
                                    items: items.clone(),
                                    headers: vec!["نام", "فایل"],
                                    render_row: move |file: File| {
                                        rsx! {
                                            tr {
                                                td {}
                                                td { "{file.name}" }
                                                td { "{file.name}" }
                                                td {
                                                    TableActions {
                                                        delete_action: Callback::new(move |id: String| -> DeleteFuture {
                                                            Box::pin(async move {
                                                                delete_product(id).await?;
                                                                Ok(())
                                                            })
                                                        }),
                                                        id: file.id,
                                                        route: "products",
                                                        on_submit: move || {
                                                            toast_api
                                                                .success(
                                                                    "با موفقیت انجام شد".to_string(),
                                                                    ToastOptions::new().duration(Duration::from_secs(5)).permanent(false),
                                                                );
                                                            files.restart();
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
                        div { "مشکلی در دریافت محصولات پیش آمده است" }
                    },
                    None => rsx! {
                        Loading {}
                    },
                }
            }
        }
    }
}
