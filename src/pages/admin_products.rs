use std::time::Duration;

use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

use crate::{
    backend::{delete_product, get_products},
    components::{Collapsible, DataTable, DeleteFuture, Loading, ProductForm, TableActions},
    types::Product,
};

#[component]
pub fn AdminProducts() -> Element {
    let mut products = use_resource(move || async move { get_products().await });
    let toast_api = use_toast();
    rsx! {

        div { class: "",
            div { class: "text-center text-2xl my-2", "محصولات" }
            Collapsible {
                ProductForm {
                    on_submit: move |_| {
                        toast_api
                            .success(
                                "با موفقیت انجام شد".to_string(),
                                ToastOptions::new().duration(Duration::from_secs(5)).permanent(false),
                            );
                        products.restart();
                    },
                }
            }

            div { class: "mt-8",
                match &*products.read() {
                    Some(Ok(items)) => {
                        if items.is_empty() {
                            rsx! { "محصولی برای نمایش وجودندارد" }
                        } else {
                            rsx! {
                                DataTable {
                                    items: items.clone(),
                                    headers: vec!["نام", "دسته بندی"],
                                    render_row: move |prod: Product| {
                                        rsx! {
                                            tr {
                                                td {}
                                                td { "{prod.name}" }
                                                td { {prod.category_name} }
                                                td {
                                                    TableActions {
                                                        delete_action: Callback::new(move |id: String| -> DeleteFuture {
                                                            Box::pin(async move {
                                                                delete_product(id).await?;
                                                                Ok(())
                                                            })
                                                        }),
                                                        id: prod.id,
                                                        route: "products",
                                                        on_submit: move || {
                                                            toast_api
                                                                .success(
                                                                    "با موفقیت انجام شد".to_string(),
                                                                    ToastOptions::new().duration(Duration::from_secs(5)).permanent(false),
                                                                );
                                                            products.restart();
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
