use crate::i18n;
use crate::router::Route;
use cv_generator::models::LifetimeCV;
use cv_generator::services::renderer::{render_cover_letter, CoverLetterInput};
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
fn download_pdf(_html: &str, iframe_id: &str, filename: &str) {
    let _ = js_sys::eval(&super::download_pdf_js(iframe_id, filename));
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
fn download_pdf(html: &str, _iframe_id: &str, filename: &str) {
    cv_generator::services::android_pdf::export_pdf(html, filename);
}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
fn download_pdf(_html: &str, _iframe_id: &str, _filename: &str) {}

#[cfg(target_arch = "wasm32")]
fn resize_iframe(iframe_id: &str) {
    let _ = js_sys::eval(&super::resize_iframe_to_content_js(iframe_id));
}

#[cfg(not(target_arch = "wasm32"))]
fn resize_iframe(_iframe_id: &str) {}

fn today_date(l: i18n::Lang) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        const EN_MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        const FR_MONTHS: [&str; 12] = [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ];
        let d = js_sys::Date::new_0();
        let day = d.get_date();
        let month = d.get_month() as usize;
        let year = d.get_full_year();
        if l == i18n::Lang::Fr {
            format!("{day} {} {year}", FR_MONTHS[month])
        } else {
            format!("{} {day}, {year}", EN_MONTHS[month])
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = l;
        String::new()
    }
}

#[component]
pub fn CoverLetter() -> Element {
    let cv: Signal<LifetimeCV> = use_context();
    let lang: Signal<i18n::Lang> = use_context();
    let l = *lang.read();
    let mut body = use_signal(String::new);
    let mut recipient = use_signal(String::new);
    let mut company = use_signal(String::new);
    let mut subject = use_signal(String::new);
    let mut date = use_signal(|| today_date(l));

    let body_val = body.read().clone();
    let recipient_val = recipient.read().clone();
    let company_val = company.read().clone();
    let subject_val = subject.read().clone();
    let date_val = date.read().clone();
    let cv_ref = cv.read();
    let input = CoverLetterInput {
        body: &body_val,
        recipient: &recipient_val,
        company: &company_val,
        subject: &subject_val,
        date: &date_val,
    };
    let html = render_cover_letter(&cv_ref, &input, l);
    let name = cv_ref.personal.name.clone();
    let has_body = !body_val.trim().is_empty();
    let html_for_pdf = html.clone();

    let t_nav_back = i18n::tr("nav_back", l);
    let t_title = i18n::tr("cl_title", l);
    let t_subtitle = i18n::tr("cl_subtitle", l);
    let t_body_label = i18n::tr("cl_body_label", l);
    let t_body_placeholder = i18n::tr("cl_body_placeholder", l);
    let t_recipient = i18n::tr("cl_recipient", l);
    let t_company = i18n::tr("cl_company", l);
    let t_subject = i18n::tr("cl_subject", l);
    let t_date = i18n::tr("cl_date", l);
    let t_download = i18n::tr("cl_download", l);
    let t_download_hint = i18n::tr("pv_download_hint", l);
    let t_empty = i18n::tr("cl_empty", l);

    rsx! {
        div { class: "page",
            div { class: "page-back-row",
                Link { to: Route::Home {}, class: "page-back-link", "{t_nav_back}" }
            }
            div { class: "page-header row-between",
                div {
                    h1 { "{t_title}" }
                    p { class: "subtitle", "{t_subtitle}" }
                }
                div { class: "header-actions",
                    if has_body {
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                let fname = if name.is_empty() {
                                    "cover-letter.pdf".to_string()
                                } else {
                                    format!("{}-cover-letter.pdf", name.to_lowercase().replace(' ', "-"))
                                };
                                download_pdf(&html_for_pdf, "cover-letter-frame", &fname);
                            },
                            "{t_download}"
                        }
                    }
                }
            }
            p { class: "hint", "{t_download_hint}" }

            div { class: "tailor-layout",
                div { class: "tailor-input",
                    div { class: "field",
                        label { class: "label", "{t_body_label}" }
                        textarea {
                            class: "input textarea cl-textarea", rows: "18",
                            placeholder: "{t_body_placeholder}",
                            value: body_val.clone(),
                            oninput: move |e| body.set(e.value()),
                        }
                    }
                    div { class: "form-row",
                        div { class: "field",
                            label { class: "label", "{t_recipient}" }
                            input {
                                class: "input",
                                value: recipient_val.clone(),
                                oninput: move |e| recipient.set(e.value()),
                            }
                        }
                        div { class: "field",
                            label { class: "label", "{t_company}" }
                            input {
                                class: "input",
                                value: company_val.clone(),
                                oninput: move |e| company.set(e.value()),
                            }
                        }
                    }
                    div { class: "form-row",
                        div { class: "field",
                            label { class: "label", "{t_subject}" }
                            input {
                                class: "input",
                                value: subject_val.clone(),
                                oninput: move |e| subject.set(e.value()),
                            }
                        }
                        div { class: "field",
                            label { class: "label", "{t_date}" }
                            input {
                                class: "input",
                                value: date_val.clone(),
                                oninput: move |e| date.set(e.value()),
                            }
                        }
                    }
                }
                div {
                    if has_body {
                        iframe {
                            id: "cover-letter-frame",
                            class: "cv-iframe",
                            srcdoc: "{html}",
                            onload: move |_| resize_iframe("cover-letter-frame"),
                        }
                    } else {
                        div { class: "output-placeholder",
                            p { "{t_empty}" }
                        }
                    }
                }
            }
        }
    }
}
