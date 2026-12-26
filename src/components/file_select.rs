use crate::backend::get_files;
use crate::components::{DataTable, Loading, ZoomImage};
use crate::types::FileType;
use dioxus::prelude::*;

#[component]
pub fn FileSelect(on_select: EventHandler<String>) -> Element {
    let files = use_resource(|| async { get_files().await });
    let base_url = option_env!("BASE_URL").unwrap_or("localhost");
    rsx! {
        div {
            match &*files.read_unchecked() {
                Some(Ok(f)) => rsx! {
                    DataTable {
                        items: f.to_vec(),
                        headers: vec!["نام", "تصویر"],
                        render_row: move |file: FileType| {
                            rsx! {
                                tr {
                                    td {
                                        div {
                                            class: "btn btn-primary",
                                            onclick: move |_| { on_select.call(file.clone().url) },
                                            "انتخاب"
                                        }
                                    }
                                    td { "{file.name}" }
                                    td {
                                        ZoomImage { src: "{base_url}/{file.url}", alt: "{file.name}" }
                                    }
                                }
                            }
                        },
                    }
                },
                Some(Err(_)) => rsx! {
                    p { "مشکلی در دریافت فایلها پیش آمده است" }
                },
                None => rsx! {
                    Loading {}
                },
            }
        }
    }
}
