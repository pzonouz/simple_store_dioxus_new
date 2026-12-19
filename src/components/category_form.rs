use std::collections::HashMap;

use crate::{
    backend::{create_category, get_categories, get_category},
    types::*,
};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationErrors, ValidationErrorsKind};

#[derive(Validate, Serialize, Deserialize, Clone, PartialEq)]
struct CategoryFormData {
    #[validate(length(min = 1, message = "نام را وارد کنید"))]
    pub name: String,
    pub parent: Option<String>,
}

pub fn flat_validation_errors(
    v: ValidationErrors,
) -> HashMap<std::string::String, Vec<std::string::String>> {
    let mut flat_errors: HashMap<String, Vec<String>> = HashMap::new();
    for (name, kind) in v.0 {
        match kind {
            ValidationErrorsKind::Field(f) => {
                let mut errors: Vec<String> = vec![];
                for err in f {
                    errors.push(String::from(err.message.unwrap()));
                }
                flat_errors.insert(name.to_string(), errors);
            }
            _ => {}
        }
    }
    flat_errors
}

#[component]
pub fn CategoryForm(on_submit: EventHandler, id: Option<String>) -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(|| HashMap::new());
    let mut loading = use_signal(|| false);
    let mut categories = use_resource(move || async move { get_categories().await });
    let is_edit: Signal<bool> = use_signal(|| id.is_some());
    let category = use_resource(use_reactive!(|id| async move {
        let value = id.clone();
        match value {
            Some(v) => get_category(v).await.ok(),
            None => None,
        }
    }));
    let nav = navigator();

    rsx! {
        form {
            onsubmit: move |evt: FormEvent| async move {
                evt.prevent_default();
                loading.set(true);
                let values: CategoryFormData = evt.parsed_values().unwrap();
                errors.clear();

                let parent_uuid: Option<Uuid> = values
                    .parent
                    .as_deref()
                    .filter(|v| { !v.is_empty() })
                    .and_then(|s| { Uuid::parse_str(s).ok() });
                let category = CategoryCreate {
                    name: values.name.clone(),
                    parent: parent_uuid,
                };
                match values.validate() {
                    Ok(_) => {
                        if is_edit() {} else {
                            match create_category(category).await {
                                Ok(_) => {
                                    categories.restart();
                                    on_submit.call(());
                                }
                                Err(err) => {}
                            }
                        }
                    }
                    Err(err) => {
                        errors.set(flat_validation_errors(err));
                    }
                }
                loading.set(false)
            },
            class: "p-2 grid grid-cols-2 gap-2",
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "نام" }
                input {
                    class: "input w-full",
                    r#type: "text",
                    initial_value: if is_edit() { category().flatten().unwrap_or_default().name },
                    name: "name",
                    class: if errors().get("name").map_or(false, |e| !e.is_empty()) { "input-error" },
                }
                if let Some(errs) = errors().get("name") {
                    {
                        errs.iter()
                            .map(|e| {
                                rsx! {
                                    p { class: "label text-error -mt-1", "{e}" }
                                }
                            })
                    }
                }
            }
            fieldset { class: "fieldset w-full",
                legend { class: "fieldset-legend", "والد" }
                {
                    match &*categories.read() {
                        Some(Ok(cs)) => rsx! {
                            select { class: "select w-full", name: "parent",
                                option { selected: true, value: "", "بدون والد" }
                                for item in cs {
                                    option {
                                        value: String::from(item.id),
                                        selected: category().flatten().unwrap_or_default().parent == Some(item.id),
                                        {item.name.clone()}
                                    }
                                }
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
            button { class: "btn btn-primary", r#type: "submit",
                if loading() {
                    span { class: "loading loading-spinner" }
                } else {
                    "ثبت"
                }
            }
            if is_edit() {
                div { class: "btn btn-natural", onclick: move |_| nav.go_back(), "بازگشت" }
            }
        }
    }
}
