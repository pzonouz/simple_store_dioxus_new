use dioxus::prelude::*;
use taino_edit::dioxus::{
    set_block_type, toggle_mark, wrap_in, Attrs, Command, EditorState, KeymapProp, NodeSpec,
    SchemaBuilder, TainoEditor, Transaction, ViewPlugins,
};
use taino_edit::extensions::{
    align_center, align_justify, align_left, build_keymap_with, build_schema_with, remove_link,
    set_link, wrap_in_bullet_list, wrap_in_ordered_list, Align, Blockquote, Bold, Code, CodeBlock,
    Heading, History, Image, Italic, Link, Lists, Paragraph, Table,
};
use taino_edit::table_view::TableView;

fn extensions() -> [&'static dyn taino_edit::extensions::Extension; 13] {
    [
        &Paragraph,
        &Heading,
        &Bold,
        &Italic,
        &Code,
        &Link,
        &Image,
        &Align,
        &Blockquote,
        &CodeBlock,
        &Lists,
        &Table,
        &History,
    ]
}

/// Apply a command against the editor state signal.
fn run_cmd(mut state: Signal<EditorState>, cmd: Command) {
    let snap = state.peek().clone();
    let mut next = None;
    {
        let mut d = |tx: Transaction| next = Some(snap.apply(tx));
        cmd(&snap, Some(&mut d));
    }
    if let Some(n) = next {
        state.set(n);
    }
}

/// Build a `set_block_type("heading", level=n)` command.
fn heading_cmd(level: u64) -> Command {
    set_block_type(
        "heading",
        Attrs::from_iter([("level".into(), serde_json::json!(level))]),
    )
}
#[derive(PartialEq, Clone, Props)]
pub struct EditorProps {
    pub value: Option<String>,
    pub on_change: EventHandler<String>,
}

#[component]
pub fn Editor(props: EditorProps) -> Element {
    let base = SchemaBuilder::new()
        .node(
            "doc",
            NodeSpec {
                content: Some("block+".into()),
                ..Default::default()
            },
        )
        .node(
            "text",
            NodeSpec {
                group: Some("inline".into()),
                ..Default::default()
            },
        );
    let exts = extensions();
    let schema = build_schema_with(base, &exts, "doc").expect("schema builds");

    let doc = schema
        .parse_html(props.value.as_deref().unwrap_or(""))
        .unwrap_or_else(|_| {
            let p = schema
                .node("paragraph", Default::default(), vec![], vec![])
                .unwrap();
            schema
                .node("doc", Default::default(), vec![p], vec![])
                .unwrap()
        });
    let keymap = build_keymap_with(&extensions(), &schema, /*mac=*/ false);
    let state = use_signal(|| EditorState::new(doc, schema));

    // Toolbar buttons run a command and keep editor focus (mousedown
    // preventDefault stops the button from stealing the selection).
    let mark_cmd = move |mark: &str| {
        let schema = state.peek().schema().clone();
        if let Some(mt) = schema.mark_type(mark) {
            run_cmd(state, toggle_mark(mt.clone()));
        }
    };

    // Link command: ask the user for a URL, then dispatch set_link.
    let on_link = move |_| {
        let url = web_sys::window().and_then(|w| w.prompt_with_message("URL:").ok().flatten());
        if let Some(href) = url.filter(|s| !s.is_empty()) {
            run_cmd(state, set_link(href, None));
        }
    };
    use_effect(move || {
        let html = state.read().doc().to_html();
        props.on_change.call(html);
    });

    rsx! {
        main { class: "col-span-2",
            div {
                role: "toolbar",
                class: "flex flex-wrap gap-1 mb-2 items-center",
                div {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| mark_cmd("strong"),
                    span { class: "icon-[material-symbols--format-bold-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| mark_cmd("em"),
                    span { class: "icon-[material-symbols--format-italic-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| mark_cmd("code"),
                    span { class: "icon-[material-symbols--code] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: on_link,
                    span { class: "icon-[material-symbols--link] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, remove_link()),
                    span { class: "icon-[material-symbols--link-off] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, set_block_type("paragraph", Attrs::new())),
                    span { class: "icon-[material-symbols--format-paragraph-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, heading_cmd(1)),
                    span { class: "icon-[material-symbols--format-h1-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, heading_cmd(2)),
                    span { class: "icon-[material-symbols--format-h2-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, heading_cmd(3)),
                    span { class: "icon-[material-symbols--format-h3-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, wrap_in("blockquote", Attrs::new())),
                    span { class: "icon-[material-symbols--format-quote] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, align_left()),
                    span { class: "icon-[material-symbols--align-horizontal-left-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, align_center()),
                    span { class: "icon-[material-symbols--align-horizontal-center-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, align_left()),
                    span { class: "icon-[material-symbols--align-horizontal-right-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, align_justify()),
                    span { class: "icon-[material-symbols--format-align-justify-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, wrap_in_bullet_list()),
                    span { class: "icon-[material-symbols--format-list-bulleted-rounded] text-2xl" }
                }
                button {
                    class: "btn btn-square",
                    onmousedown: move |evt| evt.prevent_default(),
                    onclick: move |_| run_cmd(state, wrap_in_ordered_list()),
                    span { class: "icon-[material-symbols--format-list-numbered-rtl-rounded] text-2xl" }
                }
                        // button {
            //     onmousedown: move |evt| evt.prevent_default(),
            //     onclick: move |_| run_cmd(state, lift_list_item()),
            //     "⇤ Lift"
            // }
            }

            // div {
            //     role: "toolbar",
            //     style: "display:flex; flex-wrap:wrap; gap:.4rem; margin-bottom:.5rem; align-items:center;",
            //     strong { style: "font-size:.8rem; color:#555;", "Table:" }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, insert_table(3, 3)),
            //         "⊞ Insert 3×3"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, add_row_after()),
            //         "+ Row"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, add_column_after()),
            //         "+ Col"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, delete_row()),
            //         "− Row"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, delete_column()),
            //         "− Col"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, toggle_header_row()),
            //         "Header row"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: on_merge_row,
            //         "Merge row"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: on_merge_col,
            //         "Merge col"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, split_cell()),
            //         "Split cell"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, set_column_width(0, 220)),
            //         "Col wider"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, set_column_width(0, 80)),
            //         "Col narrower"
            //     }
            //     button {
            //         onmousedown: move |evt| evt.prevent_default(),
            //         onclick: move |_| run_cmd(state, delete_table()),
            //         "Delete table"
            //     }
            // }
            TainoEditor {
                state,
                keymap: KeymapProp::new(keymap),
                plugins: ViewPlugins::new(vec![Box::new(TableView::new())]),
            }

            section { style: "margin-top:1.5rem; display:grid; grid-template-columns:1fr 1fr; gap:1rem;",
                div {
                    //     "{state.read().doc().to_html()}"
                }
            }
        }
    }
}
