use dioxus::prelude::*;
use crate::{DbConn, database::DocRecord};

fn execute_search(
    db: &DbConn,
    search_text: Signal<String>,
    start_date: Signal<String>,
    end_date: Signal<String>,
    filter_tag: Signal<String>,
    mut global_docs: Signal<Vec<DocRecord>>,
) {
    if let Ok(conn) = db.lock() {
        if let Ok(filtered) = crate::database::search_documents(
            &conn, 
            &search_text.read(), 
            &start_date.read(), 
            &end_date.read(),
            &filter_tag.read()
        ) {
            global_docs.set(filtered);
        }
    }
}

#[component]
pub fn DocList() -> Element {
    let mut global_docs = use_context::<Signal<Vec<DocRecord>>>();
    let global_tags = use_context::<Signal<Vec<String>>>();
    let db_conn = use_context::<DbConn>();

    let mut search_text = use_signal(String::new);
    let mut start_date = use_signal(String::new);
    let mut end_date = use_signal(String::new);
    let mut filter_tag = use_signal(String::new);
    
    let db_1 = db_conn.clone();
    let db_2 = db_conn.clone();
    let db_3 = db_conn.clone();
    let db_4 = db_conn.clone();
    let db_maint = db_conn.clone();
    let db_refresh = db_conn.clone(); // 💡 สำหรับปุ่มรีเฟรช

    rsx! {
        div { class: "w-full space-y-4",
            div { class: "flex justify-between items-center mb-4",
                h3 { class: "text-lg font-bold text-slate-800", "Document list" }
                
                div { class: "flex gap-2",
                    // 💡 ปุ่มโหลดข้อมูลใหม่ (เคลียร์การค้นหา)
                    button {
                        class: "px-3 py-1.5 bg-blue-100 text-blue-700 hover:bg-blue-200 text-xs font-bold rounded-lg shadow-sm transition-all",
                        onclick: move |_| {
                            search_text.set(String::new());
                            start_date.set(String::new());
                            end_date.set(String::new());
                            filter_tag.set(String::new());
                            if let Ok(conn) = db_refresh.lock() {
                                if let Ok(all_docs) = crate::database::get_all_documents(&conn) {
                                    global_docs.set(all_docs);
                                }
                            }
                        },
                        "🔄 รีเฟรช"
                    }
                    button {
                        class: "px-3 py-1.5 bg-slate-700 text-white hover:bg-slate-800 text-xs font-bold rounded-lg shadow-sm transition-all",
                        onclick: move |_| {
                            if let Ok(conn) = db_maint.lock() {
                                if crate::database::run_maintenance(&conn).is_ok() {
                                    rfd::MessageDialog::new()
                                        .set_title("Maintenance")
                                        .set_description("บำรุงรักษาฐานข้อมูล (Reindex & Vacuum) เรียบร้อยแล้ว! ข้อมูลค้นหาเร็วขึ้นแล้วครับ 🚀")
                                        .set_level(rfd::MessageLevel::Info)
                                        .show();
                                }
                            }
                        },
                        "🛠 บำรุงรักษา"
                    }
                }
            }

            div { class: "bg-slate-50 p-4 rounded-xl border border-slate-200 grid grid-cols-1 gap-3",
                div { class: "grid grid-cols-3 gap-2",
                    input { 
                        class: "col-span-2 px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm",
                        placeholder: "🔍 พิมพ์ชื่อเอกสาร...",
                        value: "{search_text}",
                        oninput: move |evt| {
                            search_text.set(evt.value());
                            execute_search(&db_1, search_text, start_date, end_date, filter_tag, global_docs);
                        }
                    }
                    select {
                        class: "col-span-1 px-3 py-2 bg-white border border-slate-300 rounded-lg text-xs cursor-pointer font-bold text-slate-600",
                        onchange: move |evt| {
                            filter_tag.set(evt.value());
                            execute_search(&db_4, search_text, start_date, end_date, filter_tag, global_docs);
                        },
                        option { value: "", "📁 ทุกหมวดหมู่" }
                        for tag in global_tags.read().iter() {
                            option { value: "{tag}", "{tag}" }
                        }
                    }
                }

                div { class: "grid grid-cols-2 gap-2",
                    input { 
                        class: "px-3 py-1.5 bg-white border border-slate-300 rounded-lg text-xs",
                        r#type: "date",
                        value: "{start_date}",
                        oninput: move |evt| {
                            start_date.set(evt.value());
                            execute_search(&db_2, search_text, start_date, end_date, filter_tag, global_docs);
                        }
                     }
                    input { 
                        class: "px-3 py-1.5 bg-white border border-slate-300 rounded-lg text-xs",
                        r#type: "date",
                        value: "{end_date}",
                        oninput: move |evt| {
                            end_date.set(evt.value());
                            execute_search(&db_3, search_text, start_date, end_date, filter_tag, global_docs);
                        }
                     } 
                }
            }

            if global_docs.read().is_empty() {
                div { class: "text-center py-8 text-slate-400 border-2 border-dashed border-slate-200 rounded-lg",
                    p { class: "text-sm", "No files in system" }
                }
            } else {
                ul { class: "divide-y divide-slate-100 max-h-72 overflow-y-auto pr-1",
                    {
                        global_docs.read().iter().map(|doc| {
                            let file_path = doc.file_path.clone();
                            let file_path_for_open = file_path.clone();
                            let file_path_for_delete = file_path.clone();
                            
                            let doc_id = doc.id;
                            let doc_hash = doc.hash.clone(); 
                            let tags_list: Vec<&str> = doc.tags.split(',').filter(|s| !s.is_empty()).collect();
                            
                            let db_btn = db_conn.clone();
                            let db_btn_dup = db_conn.clone();
                            let mut docs_btn = global_docs;
                            let mut is_confirming = use_signal(|| false);
                            
                            rsx!{
                                li { key: "{doc.id}", class:"py-4 flex justify-between items-center gap-4",
                                    div { class: "min-w-0 flex-1",
                                        p { class: "font-semibold text-sm text-slate-800 truncate mb-1", "{doc.doc_name}" }
                                        p { class: "text-xs font-bold text-blue-600 truncate mb-1", "📄 {doc.file_name}" }
                                        div { class: "flex flex-wrap gap-1 mb-1",
                                            for t in tags_list { span { class: "px-2 py-0.5 bg-emerald-50 text-emerald-700 rounded text-[10px] font-bold", "{t}" } }
                                        }
                                        p { class: "text-[10px] text-slate-400 font-mono truncate",
                                            "📅 {doc.saved_date} | 📁 {doc.file_path}"
                                        }
                                    }
                                
                                    div { class: "flex gap-2",
                                    // 💡 แก้ไขในไฟล์ doc_list.rs ตรงส่วน onclick ของปุ่ม Dup?
                                    button {
                                        class: "px-3 py-1.5 bg-purple-100 text-purple-700 hover:bg-purple-200 text-xs font-bold rounded-xl transition-all shadow-sm",
                                        onclick: move |_| {
                                            // 💡 ตรวจสอบว่า Hash มีค่า (Length > 0) ก่อนส่งไป Query
                                            if doc_hash.is_empty() {
                                                rfd::MessageDialog::new().set_title("ผิดพลาด").set_description("ไฟล์นี้ไม่มีค่า Hash จึงตรวจสอบซ้ำไม่ได้").show();
                                                return;
                                            }
                                            
                                            if let Ok(conn) = db_btn_dup.lock() {
                                                if let Ok(duplicates) = crate::database::get_documents_by_hash(&conn, &doc_hash) {
                                                    if duplicates.len() > 1 {
                                                        docs_btn.set(duplicates);
                                                    } else {
                                                        rfd::MessageDialog::new()
                                                        .set_title("ผลการตรวจสอบ")
                                                        .set_description("✅ ไม่พบไฟล์ซ้ำ (มีแค่ไฟล์นี้ไฟล์เดียวครับ)")
                                                        .show();
                                                }
                                            } else {
                                                // 💡 ถ้า Query พัง ให้แสดง Error บอกผู้ใช้
                                                eprintln!("Error querying duplicates for hash: {:?}", doc_hash);
                                            }
                                        }
                                    },
                                    "Dup?"
                                },
                                
                                button { 
                                    class: format!("px-3 py-1.5 text-xs font-bold rounded-xl transition-all {}", 
                                    if *is_confirming.read() { "bg-orange-500 text-white" } else { "bg-red-100 text-red-600 hover:bg-red-200" }
                                ),
                                onclick: move |_| {
                                    if *is_confirming.read() {
                                        if let Ok(conn) = db_btn.lock() {
                                            if crate::database::delete_document(&conn, doc_id, &file_path_for_delete).is_ok() {
                                                if let Ok(updated_list) = crate::database::get_all_documents(&conn) {
                                                    docs_btn.set(updated_list);
                                                }
                                            }
                                        }
                                    } else {
                                        is_confirming.set(true);
                                                }
                                            },
                                            if *is_confirming.read() { "Confirm ?" } else { "🗑️ ลบ" }
                                        }

                                        button { class: "px-4 py-2 bg-blue-500 text-white hover:bg-blue-400 text-xs font-bold rounded-xl transition-all active:scale-95 whitespace-nowrap shadow-sm",
                                        onclick: move |_| { let _ = open::that(&file_path_for_open); },
                                        "Open"
                                        }
                                    }
                                }
                            }
                        })
                    }
                }
            }
        }
    }
}
