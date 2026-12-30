use std::{future::Future, pin::Pin, time::Duration};

use dioxus::{document::eval, prelude::*, CapturedError};
use dioxus_primitives::toast::{use_toast, ToastOptions};

pub type DeleteFuture = Pin<Box<dyn Future<Output = Result<(), CapturedError>>>>;
pub type DeleteAction = Callback<String, DeleteFuture>;

pub fn translate_error_to_persian(err: CapturedError) -> String {
    let err_string = err.to_string();
    if err_string.contains(r#"foreign key constraint "categories_parent_fkey" on table"#) {
        String::from("ابتدا زیرمجموعه ها حذف شود")
    } else if err_string
        .contains(r#"duplicate key value violates unique constraint "categories_name_key""#)
    {
        String::from("نام دسته بندی تکراری است")
    } else if err_string
        .contains(r#"duplicate key value violates unique constraint "products_name_key""#)
    {
        String::from("نام کالا تکراری است")
    } else if err_string.contains(
        r#"delete on table "categories" violates foreign key constraint "products_category_fkey" on table"#,
    ) {
        String::from("برای این دسته بندی کالا تعریف شده است")
    }
    else if err_string.contains(
        r#" File exists (os error 17)"#
    ) {
        String::from("این فایل در سرور وجود دارد")
    }else if err_string.contains(r#"duplicate key value violates unique constraint "files_name_key""#) {
        String::from("نام تکراری است")
    }
    else if err_string.contains(r#"Unsupported MimeType"#) {
        String::from("این فرمت ساپورت نمیشود")
    }else if err_string.contains(
        r#"duplicate key value violates unique constraint "users_email_key""#,
    ) {
        String::from("ایمیل قبلا ثبت نام کرده است")
    }
     else {
        err_string
    }
}
#[component]
pub fn TableActions(
    id: String,
    route: String,
    on_submit: EventHandler,
    delete_action: DeleteAction,
) -> Element {
    let toast_api = use_toast();
    let id_model = id.clone();
    rsx! {
        div { class: "flex gap-2 items-center gap-4",
            Link {
                to: format!("/admin/{}/{}", route, id),
                class: "icon-[material-symbols--edit] text-2xl cursor-pointer text-primary",
            }
            span {
                class: "icon-[material-symbols--delete-rounded] text-2xl cursor-pointer text-error",
                onclick: move |_| {
                    let command = &format!(
                        "document.getElementById('modal-{}').showModal();",
                        id_model,
                    )
                        .to_string();
                    eval(command);
                },
            }
        }

        dialog { class: "modal", id: "modal-{id}",
            div { class: "modal-box",
                div { class: "text-lg", "آیا حذف شود؟" }
                form {
                    method: "dialog",
                    class: "flex flex-row gap-2 mt-10 my-4 w-full items-center justify-around",
                    div {
                        class: "btn btn-error",
                        onclick: move |_| {
                            let id = id.clone();
                            async move {
                                match delete_action.call(id.clone()).await {
                                    Ok(_) => {
                                        let command = &format!(
                                            "document.getElementById('modal-{}').close();",
                                            id.clone(),
                                        )
                                            .to_string();
                                        eval(command);
                                        on_submit.call(());
                                    }
                                    Err(err) => {
                                        toast_api
                                            .error(
                                                "".to_string(),
                                                ToastOptions::new()
                                                    .description(translate_error_to_persian(err))
                                                    .duration(Duration::from_secs(5)),
                                            )
                                    }
                                }
                            }
                        },
                        "بله"
                    }
                    button { class: "btn btn-natural", "خیر" }
                }
            }
        }
    }
}
