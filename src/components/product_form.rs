use std::{collections::HashMap, time::Duration};

use crate::{
    backend::{create_product, edit_product, get_no_children_categories},
    components::{
        flat_validation_errors, translate_error_to_persian, Editor, FileSelect, OpenAndReferesh,
    },
    types::*,
};
use dioxus::prelude::*;
use dioxus_primitives::toast::{use_toast, ToastOptions};
use num_format::{Buffer, Locale};
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Validate, Serialize, Deserialize, Clone, PartialEq)]
struct ProductFormData {
    #[validate(length(min = 1, message = "نام را وارد کنید"))]
    pub name: String,
    #[validate(length(min = 1, message = "تعداد را وارد کنید"))]
    pub count: String,
    #[validate(length(min = 1, message = "قیمت را وارد کنید"))]
    pub price: String,
    pub category: String,
}

fn format_thousands(input: &str) -> String {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return String::from("");
    }
    let mut buf = Buffer::default();
    let n: u64 = match digits.parse() {
        Ok(v) => v,
        Err(_) => return digits,
    };
    let _ = buf.write_formatted(&n, &Locale::en);
    buf.to_string()
}

#[component]
pub fn ProductForm(on_submit: EventHandler, product: Option<Product>) -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    let mut loading = use_signal(|| false);
    let is_edit = product.is_some();
    let mut categories = use_resource(move || async move { get_no_children_categories().await });
    let unwraped_product = product.unwrap_or_default();
    let product_id = unwraped_product.clone().id;
    let mut price = use_signal(|| unwraped_product.clone().price);
    let nav = navigator();
    let mut image_url = use_signal(|| unwraped_product.image_url.clone());
    let mut file_open = use_signal(|| false);
    let base_url = option_env!("BASE_URL").unwrap_or("localhost");

    let toast_api = use_toast();
    let mut description = use_signal(|| unwraped_product.clone().description);
    rsx! {
        if file_open() {
            dialog { class: "modal modal-open bg-white w-full",
                div { class: "shadow-lg w-[90%]",
                    FileSelect {
                        on_select: move |evt| {
                            image_url.set(evt);
                            file_open.set(false)
                        },
                    }
                }
            }
        }
        form {
            onsubmit: move |evt: FormEvent| {
                async move {
                    evt.prevent_default();
                    loading.set(true);
                    let values: ProductFormData = evt.parsed_values().unwrap();
                    let payload = ProductCreate {
                        name: values.name.clone().trim().to_string(),
                        count: values.count.clone().trim().to_string(),
                        price: values.price.clone().trim().to_string(),
                        image_url: image_url.read().trim().to_string(),
                        category: uuid::Uuid::parse_str(&values.category).unwrap(),
                        description: description.read().clone().trim().to_string(),
                    };
                    match values.validate() {
                        Ok(_) => {
                            errors.clear();
                            if is_edit {
                                if edit_product(payload, product_id)
                                    .await.is_ok()
                                {
                                    categories.restart();
                                    on_submit.call(());
                                }
                            } else {
                                match create_product(payload).await {
                                    Ok(_) => {
                                        categories.restart();
                                        document::eval(
                                            r#"document.querySelector("form").reset();"#,
                                        );
                                        on_submit.call(());
                                    }
                                    Err(err) => {
                                        toast_api
                                            .error(
                                                "".to_string(),
                                                ToastOptions::new()
                                                    .description(translate_error_to_persian(err))
                                                    .duration(Duration::from_secs(5)),
                                            );
                                    }
                                }
                            };
                        }
                        Err(err) => {
                            errors.set(flat_validation_errors(err));
                        }
                    }
                    loading.set(false);
                }
            },
            class: "p-2 grid grid-cols-2 gap-2",
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "نام" }
                input {
                    class: "input w-full",
                    r#type: "text",
                    initial_value: unwraped_product.clone().name,
                    name: "name",
                    class: if errors().get("name").is_some_and(|e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("name") {
                    for e in errs.iter() {
                        p { class: "label text-error -mt-1", "{e}" }
                    }
                }
            }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "دسته بندی" }
                {
                    match &*categories.read() {
                        Some(Ok(cs)) => rsx! {
                            div { class: "join",
                                select { class: "select w-full join-item", name: "category",
                                    for item in cs {
                                        option {
                                            value: item.id.to_string(),
                                            selected: unwraped_product.clone().category == item.id,
                                            "{item.name}"
                                        }
                                    }
                                }
                                OpenAndReferesh { entity: "categories", resource: categories, class: "join-item" }
                            }
                        },
                        Some(Err(_)) => rsx! {
                            div { class: "w-full h-10 flex items-center",
                                "امکان دریافت دسته بندی ها وجود ندارد"
                            }
                        },
                        None => rsx! {
                            div { class: "skeleton h-10 w-full" }
                        },
                    }
                }
            }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "تعداد" }
                input {
                    class: "input w-full",
                    r#type: "text",
                    initial_value: unwraped_product.clone().count,
                    class: if errors().get("count").is_some_and(|e| !e.is_empty()) { "input-error" },
                    name: "count",
                }
                if let Some(errs) = errors().get("count") {
                    for e in errs.iter() {
                        p { class: "label text-error -mt-1", "{e}" }
                    }
                }
            }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "قیمت" }
                input {
                    class: "input w-full",
                    r#type: "text",
                    value: "{price}",
                    oninput: move |evt| {
                        let formatted = format_thousands(&evt.value());
                        price.set(formatted);
                    },
                    class: if errors().get("price").is_some_and(|e| !e.is_empty()) { "input-error" },
                    name: "price",
                }
                if let Some(errs) = errors().get("price") {
                    for e in errs.iter() {
                        p { class: "label text-error -mt-1", "{e}" }
                    }
                }
            }
            if image_url().clone().is_empty() {
                div {
                    class: "btn btn-primary",
                    onclick: move |_| {
                        file_open.set(true);
                    },
                    "افزودن تصویر"
                }
            } else {
                div { class: "w-24 h-24 relative",
                    span {
                        class: "icon-[material-symbols--close] absolute top-2
                    right-2 btn btn-circle btn-error text-lg",
                        onclick: move |_| {
                            image_url.clear();
                        },
                    }
                    img { src: "{base_url}/{image_url}", class: "w-24 h-24" }
                }
            }

            Editor {
                on_change: move |input: String| {
                    description.set(input);
                },
                value: description.read().clone(),
            }
            button { class: "btn btn-primary", r#type: "submit",
                if loading() {
                    span { class: "loading loading-spinner" }
                } else {
                    "ثبت"
                }
            }
            if is_edit {
                div { class: "btn btn-natural", onclick: move |_| nav.go_back(), "بازگشت" }
            }
        }
    }
}
