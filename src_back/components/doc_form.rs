use dioxus::prelude::*;
use rfd::FileDialog;
use crate::DbConn;
use crate::database::{save_document_to_system, get_all_documents, get_available_tags, add_new_tag, DocRecord};

#[component]
pub fn DocForm() -> Element {
    let mut document_name = use_signal(|| String::new());
    let mut selected_path = use_signal(|| String::new());
    
    // State จัดการ Tags 
    let mut selected_tags = use_signal(Vec::<String>::new);
    let mut custom_tag_input = use_signal(|| String::new());

    let db_conn = use_context::<DbConn>();
    let mut global_docs = use_context::<Signal<Vec<DocRecord>>>();
    let mut global_tags = use_context::<Signal<Vec<String>>>();

    // 💡 วิธีแก้: ทำการ Clone Arc เตรียมไว้ให้แต่ละปุ่มแยกกัน
    let db_conn_for_add_tag = db_conn.clone();
    let db_conn_for_save = db_conn.clone();

    let pick_file = move |_| {
        if let Some(path) = FileDialog::new().pick_file() {
            selected_path.set(path.display().to_string());
        }
    };

    let is_disabled = document_name.read().is_empty() || selected_path.read().is_empty();
    let button_color_class = if is_disabled {
        "bg-slate-200 text-slate-400 cursor-not-allowed"
    } else {
        "bg-blue-600 hover:bg-blue-700 text-white shadow-md active:scale-[0.99]"
    };

    rsx!{
        div { class: "w-full space-y-6",
            h3 { class: "text-lg font-bold text-slate-800 mb-2", "Add new file to system" }

            div { class: "flex flex-col gap-1.5",
                label { class: "text-xs font-bold uppercase tracking-wider text-slate-500", "Name the file" }
                input {
                    class: "w-full px-4 py-3 bg-slate-50 border border-slate-200 rounded-xl focus:outline-none focus:ring-2 focus:ring-blue-500/20 text-slate-700 transition-all placeholder:text-slate-300",
                    placeholder: "คำสั่งสำนักงาน หนังสือสั่งการ โครงการฯ",
                    value: "{document_name}",
                    oninput: move |evt| document_name.set(evt.value()),
                }
            }

            // แผงเลือก Tags และสร้าง Tag ใหม่
            div { class: "flex flex-col gap-2 pt-2 border-t border-slate-100 mt-2",
                label { class: "text-xs font-bold uppercase tracking-wider text-slate-500", "Select Tags (หมวดหมู่)" }
                
                // ปุ่มป้ายกำกับ
                div { class: "flex flex-wrap gap-2 mb-2",
                    {
                        global_tags.read().iter().map(|tag| {
                            let is_active = selected_tags.read().contains(tag);
                            let t_clone = tag.clone();
                            
                            rsx! {
                                button {
                                    class: format!("px-3 py-1.5 text-xs font-bold rounded-lg border transition-all {}", 
                                        if is_active { "bg-emerald-100 border-emerald-300 text-emerald-700 shadow-sm" } 
                                        else { "bg-white border-slate-200 text-slate-500 hover:bg-slate-50" }
                                    ),
                                    onclick: move |_| {
                                        let mut current = selected_tags.read().clone();
                                        if current.contains(&t_clone) {
                                            current.retain(|x| x != &t_clone);
                                        } else {
                                            current.push(t_clone.clone());
                                        }
                                        selected_tags.set(current);
                                    },
                                    if is_active { "✓ " } else { "+ " }
                                    "{tag}"
                                }
                            }
                        })
                    }
                }

                // สร้าง Tag ใหม่
                div { class: "flex gap-2",
                    input {
                        class: "flex-1 px-3 py-2 bg-slate-50 border border-slate-200 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-emerald-500",
                        placeholder: "สร้างแท็กใหม่...",
                        value: "{custom_tag_input}",
                        oninput: move |evt| custom_tag_input.set(evt.value()),
                    }
                    button {
                        class: "px-3 py-2 bg-slate-700 text-white text-xs font-bold rounded-xl hover:bg-slate-800 disabled:opacity-50",
                        disabled: custom_tag_input.read().is_empty(),
                        onclick: move |_| {
                            let new_tag = custom_tag_input.read().to_string();
                            // 💡 ใช้ตัวแปรที่ Clone มาเฉพาะสำหรับปุ่ม Add
                            if let Ok(conn) = db_conn_for_add_tag.lock() {
                                let _ = add_new_tag(&conn, &new_tag);
                                if let Ok(tags) = get_available_tags(&conn) {
                                    global_tags.set(tags);
                                }
                            }
                            custom_tag_input.set(String::new());
                        },
                        "Add"
                    }
                }
            }

            // เลือกไฟล์
            div { class: "flex flex-col gap-1.5 pt-4 border-t border-slate-100",
                label { class: "text-xs font-bold uppercase tracking-wider text-slate-500", "Select the file" }
                div { class: "grid grid-cols-4 gap-3 items-center",
                    button {
                        class: "col-span-1 px-3 py-3 bg-slate-100 hover:bg-slate-200 text-slate-700 text-xs font-bold rounded-xl border border-slate-200 transition-colors whitespace-nowrap",
                        onclick: pick_file,
                        "📁 Select file"
                    }
                    div { class: "col-span-3 px-4 py-3 bg-slate-50 border border-slate-200 rounded-xl min-h-[46px] flex items-center overflow-hidden",
                        if selected_path.read().is_empty() {
                            span { class: "text-xs text-slate-400 italic", "No file selected..." }
                        } else {
                            span { class: "text-xs text-slate-600 font-mono truncate", "{selected_path}" }
                        }
                    }
                }
            }

            div { class: "pt-4",
                button {
                    class: "w-full py-3.5 font-bold rounded-xl transition-all text-sm tracking-wide {button_color_class}",
                    disabled: is_disabled,
                    onclick: move |_| {
                        // 💡 ใช้ตัวแปรที่ Clone มาเฉพาะสำหรับปุ่ม Save
                        if let Ok(conn) = db_conn_for_save.lock() {
                            let name_str = document_name.read().to_string();
                            let path_str = selected_path.read().to_string();
                            let tags_str = selected_tags.read().join(",");

                            match save_document_to_system(&conn, &name_str, &path_str, &tags_str) {
                                Ok(_) => {
                                    if let Ok(updated_list) = get_all_documents(&conn) {
                                        global_docs.set(updated_list);
                                    }
                                    document_name.set(String::new());
                                    selected_path.set(String::new());
                                    selected_tags.set(Vec::new());
                                }
                                Err(err) => eprintln!("Error: {}", err),
                            };
                        }
                    },
                    "💾 Save Document"
                }
            }
        }
    }
}