use dioxus::prelude::*;

#[component]
pub fn OpenAndReferesh<T>(
    entity: String,
    class: Option<String>,
    resource: Resource<Result<Vec<T>>>,
) -> Element
where
    T: 'static,
{
    let unwraped_class = class.unwrap_or_else(|| "".to_string());
    rsx! {
        div { class: format!("flex items-center gap-2 {unwraped_class}"),
            div {
                class: "btn btn-primary",
                onclick: move |_| {
                    document::eval(
                        &format!(
                            "window.open('{}','_blank','width=800,height=600,top=100,left=200');",
                            entity,
                        ),
                    );
                },
                span { class: "icon-[material-symbols--add-2-rounded]" }
            }
            div {
                class: "btn btn-primary",
                onclick: move |_| {
                    resource.restart();
                },
                span { class: "icon-[material-symbols--refresh]" }
            }
        }
    }
}
