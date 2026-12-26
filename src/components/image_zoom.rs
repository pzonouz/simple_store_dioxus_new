use dioxus::prelude::*;

#[component]
pub fn ZoomImage(src: String, alt: String) -> Element {
    const SIZE: f64 = 64.0; // box width and height in px
    const ZOOM: f64 = 5.0;

    let mut origin = use_signal(|| (50.0, 50.0));
    let mut hovered = use_signal(|| false);

    let (x, y) = origin();
    let scale = if hovered() { ZOOM } else { 1.0 };

    rsx! {
        div {
            style: "width: {SIZE}px; height: {SIZE}px; overflow: hidden; cursor: zoom-in;",
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            onmousemove: move |evt| {
                let pos = evt.element_coordinates();
                origin.set((pos.x / SIZE * 100.0, pos.y / SIZE * 100.0));
            },
            img {
                src: "{src}",
                alt: "{alt}",
                style: "width: 100%; height: 100%; object-fit: cover; pointer-events: none; transition: transform 0.15s ease-out; transform: scale({scale}); transform-origin: {x}% {y}%;",
            }
        }
    }
}
