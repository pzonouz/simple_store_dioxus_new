use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        div { id: "hero", class: "mt-[15px] relative overflow-hidden",

            img {
                src: "/images/hero-trimmed.webp",
                class: "absolute inset-0 w-full",
            }

            // Gradient overlay
            div { class: "absolute inset-0 bg-gradient-to-l from-[#032b55]/95 via-[#064477]/80 to-transparent" }

            // Content
            div {
                dir: "rtl",
                class: "relative z-10 flex flex-col justify-center items-start text-right  p-8 md:p-16 text-white max-w-3xl ml-auto",

                span { class: "text-sm md:text-base font-semibold tracking-wide text-cyan-300 mb-5",
                    "تخصص، کیفیت و اعتماد"
                }

                h1 { class: "text-3xl md:text-5xl font-extrabold leading-[1.5] mb-5",
                    "راهکارهای تخصصی در دنیای مواد شیمیایی"
                }

                div { class: "flex flex-col gap-5 text-base md:text-lg font-medium",

                    for (index , service) in [
                        "تأمین و فروش مواد شیمیایی آزمایشگاهی",
                        "سنتز و تولید سفارشی مواد شیمیایی",
                        "انجام آزمون‌های تخصصی و آنالیز شیمیایی",
                    ]
                        .iter()
                        .enumerate()
                    {
                        div { class: "flex items-center gap-3",

                            span { class: "flex items-center justify-center w-7 h-7 rounded-full bg-cyan-400/20 border border-cyan-300/50 text-cyan-300 text-sm shrink-0",
                                "{index + 1}"
                            }

                            span { "{service}" }
                        }
                    }
                }

            }
        }
    }
}
