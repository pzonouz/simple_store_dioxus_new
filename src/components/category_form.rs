use std::{collections::HashMap, time::Duration};

use crate::{
    backend::{create_category, edit_category, get_categories, get_category},
    components::translate_error_to_persian,
    types::*,
};
use dioxus::{logger::tracing, prelude::*};
use dioxus_primitives::toast::{use_toast, ToastOptions};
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
        if let ValidationErrorsKind::Field(f) = kind {
            let mut errors: Vec<String> = vec![];
            for err in f {
                errors.push(String::from(err.message.unwrap()));
            }
            flat_errors.insert(name.to_string(), errors);
        }
    }
    flat_errors
}
#[component]
pub fn CategoryForm(on_submit: EventHandler, id: Option<String>) -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(HashMap::new);
    let mut loading = use_signal(|| false);
    let is_edit = id.is_some();
    let mut categories = use_resource(move || async move { get_categories().await });
    let id_for_resource = id.clone();
    let category = use_resource(move || {
        let id = id_for_resource.clone();
        async move {
            match id {
                Some(v) => get_category(v).await.ok(),
                None => None,
            }
        }
    });
    let flatten_category = category().flatten();
    let nav = navigator();

    let toast_api = use_toast();
    rsx! {
        form {
            onsubmit: move |evt: FormEvent| {
                let value = id.clone();
                async move {
                    evt.prevent_default();
                    loading.set(true);
                    let values: CategoryFormData = evt.parsed_values().unwrap();
                    errors.clear();

                    let parent_uuid: Option<Uuid> = values
                        .parent
                        .as_deref()
                        .filter(|v| !v.is_empty())
                        .and_then(|s| Uuid::parse_str(s).ok());

                    let payload = CategoryCreate {
                        name: values.name.clone().trim().to_string(),
                        parent: parent_uuid,
                    };

                    match values.validate() {
                        Ok(_) => {
                            if let Some(edit_id) = value {
                                match edit_category(payload, edit_id.clone()).await {
                                    Ok(_) => {
                                        categories.restart();
                                        on_submit.call(());
                                    }
                                    Err(err) => {}
                                }
                            } else {
                                match create_category(payload).await {
                                    Ok(_) => {
                                        categories.restart();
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
                    initial_value: flatten_category.clone().map(|c| c.name).unwrap_or_default(),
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
                legend { class: "fieldset-legend", "والد" }
                {
                    match &*categories.read() {
                        Some(Ok(cs)) => rsx! {
                            select { class: "select w-full", name: "parent",
                                option { selected: true, value: "", "بدون والد" }
                                for item in cs {
                                    option {
                                        value: item.id.to_string(),
                                        selected: flatten_category.clone().map(|c| c.parent == Some(item.id)).unwrap_or(false),
                                        "{item.name}"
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
            if is_edit {
                div { class: "btn btn-natural", onclick: move |_| nav.go_back(), "بازگشت" }
            }
        }
    }
}
