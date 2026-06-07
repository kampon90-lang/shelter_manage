use std::sync::{Arc, Mutex};
use dioxus::prelude::*;

mod components;
use components::{DocForm, DocList};

mod database;
use database::{init_db, get_all_documents, get_available_tags, DocRecord}; // ดึง get_available_tags มาใช้
use rusqlite::Connection;

pub type DbConn = Arc<Mutex<Connection>>;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let shared_conn = use_hook(|| {
        let conn = init_db().expect("Cannot init db");
        Arc::new(Mutex::new(conn))
    });

    use_context_provider(|| shared_conn.clone());

    let global_docs_signal = use_signal(Vec::<DocRecord>::new);
    let mut global_docs = use_context_provider(|| global_docs_signal);

    let global_tags_signal = use_signal(Vec::<String>::new);
    let mut global_tags = use_context_provider(|| global_tags_signal);

    use_effect(move || {
        // 💡 ใช้บล็อก {} เพื่อให้ Guard ถูกทำลายทันทีที่ทำงานในบล็อกนี้จบ
        {
            if let Ok(conn) = shared_conn.lock() {
                if let Ok(updated_list) = get_all_documents(&conn) {
                    global_docs.set(updated_list);
                }
                if let Ok(tags) = get_available_tags(&conn) {
                    global_tags.set(tags);
                }
            }
        }
    });

    // 💡 แก้ไข: ไม่ต้อง match ตัว Lock() ใน rsx! เพราะจะทำให้เกิดการค้างสิทธิ์
    // เรามั่นใจว่า shared_conn ทำงานได้ เพราะเรา init_db() ไปแล้วใน use_hook
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }
        div { class: "min-h-screen bg-slate-900 py-12 px-6 antialiased text-slate-600",
            div { class: "max-w-xl mx-auto bg-slate-200 p-8 rounded-2xl shadow-xl border border-slate-200/50",
                div { class: "mb-10 text-center border-b border-slate-900 pb-6",
                    h1 { class: "text-3xl font-black text-slate-800 tracking-tight mb-2", "Management" }
                    p { class: "text-sm text-slate-400 font-medium", "Document Tag & File System" }
                }
                DocForm {}
                div { class: "my-8 border-t border-slate-900" }
                DocList {}
            }
        }
    }
}