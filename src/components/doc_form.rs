use dioxus::prelude::*;
use rfd::FileDialog;
use std::path::Path;
use crate::DbConn;
use crate::database::{save_document_to_system, get_all_documents, get_available_tags};

#[component]
pub fn DocForm() -> Element {
    let mut document_name = use_signal(|| String::new());
    let mut selected_path = use_signal(|| String::new());
    
    let mut selected_tags = use_signal(Vec::<String>::new);
    let mut custom_tag_input = use_signal(|| String::new());

    let db_conn = use_context::<DbConn>();
    let mut global_docs = use_context::<Signal<Vec<crate::database::DocRecord>>>();
    let mut global_tags = use_context::<Signal<Vec<String>>>();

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

            div { class: "flex flex-col gap-2 pt-2 border-t border-slate-100 mt-2",
                label { class: "text-xs font-bold uppercase tracking-wider text-slate-500", "Select Tags (หมวดหมู่)" }
                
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
                            if let Ok(conn) = db_conn_for_add_tag.lock() {
                                let _ = crate::database::add_new_tag(&conn, &new_tag);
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
                        if let Ok(conn) = db_conn_for_save.lock() {
                            let name_str = document_name.read().to_string();
                            let path_str = selected_path.read().to_string();
                            let tags_str = selected_tags.read().join(",");
                            
                            match crate::database::compute_file_hash(Path::new(&path_str)) {
                                Ok(hash) => {
                                    // 💡 เช็คว่ามีไฟล์นี้ในระบบหรือยัง
                                    let dup_count = {
                                        let mut stmt = conn.prepare("SELECT COUNT(*) FROM documents WHERE hash = ?1").unwrap();
                                        stmt.query_row(rusqlite::params![hash.clone()], |row| row.get(0)).unwrap_or(0)
                                    };

                                    let mut should_save = true;

                                    // 💡 ถ้าเจอไฟล์ซ้ำ ถามผู้ใช้ก่อน
                                    if dup_count > 0 {
                                        let user_choice = rfd::MessageDialog::new()
                                            .set_title("⚠️ ตรวจพบไฟล์ซ้ำ")
                                            .set_description("ไฟล์นี้มีอยู่ในระบบแล้ว คุณแน่ใจหรือไม่ว่าต้องการเพิ่มไฟล์นี้ซ้ำเข้าสู่ระบบอีกครั้ง?")
                                            .set_level(rfd::MessageLevel::Warning)
                                            .set_buttons(rfd::MessageButtons::YesNo)
                                            .show();
                                        
                                        if user_choice == rfd::MessageDialogResult::No {
                                            should_save = false;
                                        }
                                    }

                                    // 💡 ถ้าให้เซฟ (ไม่ซ้ำ หรือกดยืนยันแล้ว)
                                    if should_save {
                                        match save_document_to_system(&conn, &name_str, &path_str, &tags_str, hash) {
                                            Ok(_) => {
                                                match get_all_documents(&conn) {
                                                    Ok(updated_list) => {
                                                        global_docs.set(updated_list);
                                                    },
                                                    Err(e) => {
                                                        rfd::MessageDialog::new()
                                                            .set_title("โหลดข้อมูลล้มเหลว")
                                                            .set_description(&format!("เซฟสำเร็จ แต่ดึงข้อมูลมาแสดงไม่ได้: {}", e))
                                                            .set_level(rfd::MessageLevel::Error)
                                                            .show();
                                                    }
                                                }
                                                document_name.set(String::new());
                                                selected_path.set(String::new());
                                                selected_tags.set(Vec::new());
                                            }
                                            Err(err) => {
                                                rfd::MessageDialog::new()
                                                    .set_title("เกิดข้อผิดพลาดในการเซฟ")
                                                    .set_description(&err)
                                                    .set_level(rfd::MessageLevel::Error)
                                                    .show();
                                            }
                                        };
                                    }
                                },
                                Err(err) => {
                                    rfd::MessageDialog::new()
                                        .set_title("ไม่สามารถอ่านไฟล์ได้")
                                        .set_description(&err)
                                        .set_level(rfd::MessageLevel::Error)
                                        .show();
                                }
                            }
                        }
                    },
                    "💾 Save Document"
                }
            }
        }
    }
}