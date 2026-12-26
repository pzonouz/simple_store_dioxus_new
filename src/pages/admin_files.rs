use std::time::Duration;

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

use crate::{
    backend::{delete_file, get_files},
    components::{
        Collapsible, DataTable, DeleteFuture, FileForm, Loading, TableActions, ZoomImage,
    },
    types::FileType,
};

#[component]
pub fn AdminFiles() -> Element {
    let mut files = use_resource(move || async move { get_files().await });
    let toast_api = use_toast();
    let current_dir = option_env!("BASE_URL").unwrap_or("localhost").to_string();
    rsx! {
        div { class: "",
            div { class: "text-center text-2xl my-2", "فایلها" }
            Collapsible {
                FileForm { on_submit: move |_| { files.restart() } }
            }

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
                                    render_row: move |file: FileType| {
                                        rsx! {
                                            tr {
                                                td {}
                                                td { "{file.name}" }
                                                td {
                                                    div { class: "",
                                                        ZoomImage { src: "{current_dir}/{file.url}", alt: "{file.name}" }
                                                    }
                                                }
                                                td {
                                                    TableActions {
                                                        delete_action: Callback::new(move |id: String| -> DeleteFuture {
                                                            Box::pin(async move {
                                                                delete_file(id).await?;
                                                                Ok(())
                                                            })
                                                        }),
                                                        id: file.id,
                                                        route: "files",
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
                        div { "مشکلی در دریافت فایلها پیش آمده است" }
                    },
                    None => rsx! {
                        Loading {}
                    },
                }
            }
        }
    }
}
