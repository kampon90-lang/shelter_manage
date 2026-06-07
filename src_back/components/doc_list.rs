use dioxus::prelude::*;
use crate::{DbConn, database::DocRecord};

// ฟังก์ชันค้นหาและกรองข้อมูลแบบเจาะลึก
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

    // States สำหรับการค้นหา
    let mut search_text = use_signal(String::new);
    let mut start_date = use_signal(String::new);
    let mut end_date = use_signal(String::new);
    let mut filter_tag = use_signal(String::new);
    
    // เตรียม Clone สำหรับระบบ Search
    let db_1 = db_conn.clone();
    let db_2 = db_conn.clone();
    let db_3 = db_conn.clone();
    let db_4 = db_conn.clone();

    rsx! {
        div { class: "w-full space-y-4",
            h3 { class: "text-lg font-bold text-slate-800 mb-4", "Document list" }

            // แผงค้นหาและตัวกรอง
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

            // แสดงรายการเอกสาร
            if global_docs.read().is_empty() {
                div { class: "text-center py-8 text-slate-400 border-2 border-dashed border-slate-200 rounded-lg",
                    p { class: "text-sm", "No files in system" }
                }
            } else {
                ul { class: "divide-y divide-slate-100 max-h-72 overflow-y-auto pr-1",
                    {
                        global_docs.read().iter().map(|doc| {
                            let file_path = doc.file_path.clone();
                            let doc_id = doc.id;
                            let file_name = doc.file_name.clone();
                            let tags_list: Vec<&str> = doc.tags.split(',').filter(|s| !s.is_empty()).collect();
                            
                            // Clone DB และ Docs สำหรับปุ่มกด
                            let db_btn = db_conn.clone();
                            let mut docs_btn = global_docs;
                            let mut is_confirming = use_signal(|| false);

                            rsx!{
                                li { key: "{doc.id}", class:"py-4 flex justify-between items-center gap-4",
                                    div { class: "min-w-0 flex-1",
                                        p { class: "font-semibold text-sm text-slate-800 truncate mb-1", "{doc.doc_name}" }
                                        div { class: "flex flex-wrap gap-1",
                                            for t in tags_list { span { class: "px-2 py-0.5 bg-emerald-50 text-emerald-700 rounded text-[10px] font-bold", "{t}" } }
                                        }
                                        p { class: "text-xs text-slate-400 font-mono truncate",
                                            "📅 {doc.saved_date} | 📁 {doc.file_path}"
                                        }
                                    }

                                    div { class: "flex gap-2",
                                        button { class: "px-4 py-2 bg-blue-500 text-white hover:bg-blue-400 text-xs font-bold rounded-xl transition-all active:scale-95 whitespace-nowrap shadow-sm",
                                            onclick: move |_| { let _ = open::that(&file_path); },
                                            "Open"
                                        }

                                        button { 
                                            class: format!("px-3 py-1.5 text-xs font-bold rounded-xl transition-all {}", 
                                                if *is_confirming.read() { "bg-orange-500 text-white" } else { "bg-red-100 text-red-600 hover:bg-red-200" }
                                            ),
                                            onclick: move |_| {
                                                if *is_confirming.read() {
                                                    if let Ok(conn) = db_btn.lock() {
                                                        if crate::database::delete_document(&conn, doc_id, &file_name).is_ok() {
                                                            if let Ok(updated_list) = crate::database::get_all_documents(&conn) {
                                                                docs_btn.set(updated_list);
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    is_confirming.set(true);
                                                }
                                            },
                                            if *is_confirming.read() { "Confirm ?" } else { "🗑️" }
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