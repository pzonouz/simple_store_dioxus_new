use std::time::Duration;

use crate::{
    backend::get_product,
    components::{Loading, ProductForm},
};
use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};

#[component]
pub fn AdminProductsEdit(id: String) -> Element {
    let nav = navigator();
    let toast_api = use_toast();
    let product = use_resource(move || {
        let id = id.clone();
        async move { get_product(id).await }
    });
    rsx! {
        div { class: "my-6 text-center font-bold", "ویرایش محصول" }
        match &*product.read() {
            Some(Ok(p)) => rsx! {
                ProductForm {
                    on_submit: move || {
                        toast_api
                            .success(
                                String::from(""),
                                ToastOptions::new()
                                    .duration(Duration::from_secs(5))
                                    .description("با موفقیت انجام شد")
                                    .permanent(false),
                            );
                        nav.push("/admin/products");
                    },
                    product: p.clone(),
                }
            },
            Some(Err(_)) => rsx! {
                p { "مشکلی در دریافت محصول پیش آمده است" }
            },
            None => rsx! {
                Loading {}
            },
        }

    }
}
