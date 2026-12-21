use dioxus::prelude::*;

#[component]
pub fn DataTable<T: Clone + PartialEq + 'static>(
    items: Vec<T>,
    headers: Vec<&'static str>,
    render_row: Callback<T, Element>,
) -> Element {
    rsx! {
        table { class: "table py-4",
            thead {
                tr {
                    th {}
                    for h in headers {
                        th { "{h}" }
                    }
                }
            }
            tbody {
                for item in items.iter() {
                    {render_row.call(item.clone())}
                }
            }
        }
    }
}
