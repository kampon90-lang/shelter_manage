use rusqlite::{Connection, Result};
use std::fs;
use std::path::Path;
use chrono::Local;

#[derive(Clone, Debug)]
pub struct DocRecord {
    pub id: i32,
    pub doc_name: String,
    pub file_name: String,
    pub file_path: String,
    pub saved_date: String,
    pub tags: String, // 💡 เพิ่มฟิลด์เก็บ Tag เข้ามาใหม่
}

pub fn init_db() -> Result<Connection> {
    let conn = Connection::open("storage.db")?;
    
    // 1. ตารางเก็บเอกสาร (เพิ่มคอลัมน์ tags)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS documents (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            doc_name TEXT NOT NULL,
            file_name TEXT NOT NULL,
            file_path TEXT NOT NULL,
            saved_date TEXT NOT NULL,
            tags TEXT NOT NULL DEFAULT ''
        )",
        (),
    )?;

    // 2. ตารางเก็บรายชื่อ Tag ทั้งหมดที่มีในระบบ
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tags (
            name TEXT PRIMARY KEY
        )",
        (),
    )?;

    // 3. ฝัง Tag มาตรฐานให้ครั้งแรกที่สร้างแอป
    let count: i32 = conn.query_row("SELECT COUNT(*) FROM tags", (), |row| row.get(0))?;
    if count == 0 {
        let default_tags = vec!["งานด่วน", "หนังสือภายใน", "หนังสือภายนอก", "คำสั่งส่วนบุคคล"];
        for tag in default_tags {
            conn.execute("INSERT INTO tags (name) VALUES (?1)", (tag,))?;
        }
    }

    Ok(conn)
}

// โหลดรายชื่อ Tag ทั้งหมดมาทำปุ่ม
pub fn get_available_tags(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT name FROM tags ORDER BY name")?;
    let tags_iter = stmt.query_map((), |row| row.get(0))?;
    let mut tags = Vec::new();
    for t in tags_iter {
        if let Ok(tag) = t { tags.push(tag); }
    }
    Ok(tags)
}

// ฟังก์ชันสำหรับพิมพ์สร้าง Tag ใหม่เอง
pub fn add_new_tag(conn: &Connection, tag_name: &str) -> Result<()> {
    conn.execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", (tag_name,))?;
    Ok(())
}

// เซฟเอกสารพร้อมแนบ Tag
pub fn save_document_to_system(conn: &Connection, custom_name: &str, source_path_str: &str, tags_str: &str) -> Result<(), String> {
    if !Path::new("./data").exists() {
        fs::create_dir_all("./data").map_err(|e| format!("Create failed: {e}"))?;
    }
    let source_path = Path::new(source_path_str);
    if !source_path.exists() {
        return Err("ไม่พบไฟล์ต้นทาง".to_string());
    }
    let extension = source_path.extension().and_then(|ext| ext.to_str()).unwrap_or("dat");

    let current_date = Local::now().format("%Y-%m-%d").to_string();
    let current_time = Local::now().format("%H%M%S").to_string();
    let new_file_name = format!("{}_{}_{}.{}", custom_name, current_date, current_time, extension);
    let target_path_str = format!("./data/{}", new_file_name);

    fs::copy(source_path, &target_path_str).map_err(|e| format!("Copy failed: {e}"))?;

    conn.execute(
        "INSERT INTO documents (doc_name, file_name, file_path, saved_date, tags) VALUES (?1, ?2, ?3, ?4, ?5)",
        (custom_name, &new_file_name, &target_path_str, &current_date, tags_str),
    ).map_err(|e| format!("Insert failed: {e}"))?;
    Ok(())
}

// โหลดเอกสารทั้งหมด
pub fn get_all_documents(conn: &Connection) -> Result<Vec<DocRecord>> {
    search_documents(conn, "", "", "", "") // ใช้ฟังก์ชันค้นหาแทนเพื่อให้โค้ดไม่ซ้ำซ้อน
}

// 💡 หัวใจสำคัญ: ฟังก์ชันค้นหาครอบจักรวาล (ชื่อ, วันที่, Tag)
pub fn search_documents(conn: &Connection, query_text: &str, start_date: &str, end_date: &str, filter_tag: &str) -> Result<Vec<DocRecord>> {
    let mut sql = "SELECT id, doc_name, file_name, file_path, saved_date, tags FROM documents WHERE 1=1".to_string();
    let mut params: Vec<String> = Vec::new();

    if !query_text.is_empty() {
        sql.push_str(" AND doc_name LIKE ?");
        params.push(format!("%{}%", query_text));
    }
    if !start_date.is_empty() {
        sql.push_str(" AND saved_date >= ?");
        params.push(start_date.to_string());
    }
    if !end_date.is_empty() {
        sql.push_str(" AND saved_date <= ?");
        params.push(end_date.to_string());
    }
    if !filter_tag.is_empty() {
        sql.push_str(" AND tags LIKE ?");
        params.push(format!("%{}%", filter_tag)); // ค้นหาป้ายกำกับ
    }

    sql.push_str(" ORDER BY id DESC");
    let mut stmt = conn.prepare(&sql)?;
    let sql_params = rusqlite::params_from_iter(params.iter());

    let doc_iter = stmt.query_map(sql_params, |row| {
        Ok(DocRecord {
            id: row.get(0)?,
            doc_name: row.get(1).unwrap_or_default(),
            file_name: row.get(2).unwrap_or_default(),
            file_path: row.get(3).unwrap_or_default(),
            saved_date: row.get(4).unwrap_or_default(),
            tags: row.get(5).unwrap_or_default(),
        })
    })?;

    let mut docs = Vec::new();
    for doc in doc_iter {
        if let Ok(d) = doc { docs.push(d); }
    }
    Ok(docs)
}

pub fn delete_document(conn: &Connection, id: i32, file_name: &str) -> Result<()> {
    // 1. ลบไฟล์จริง
    let file_path = format!("./data/{}", file_name);
    if Path::new(&file_path).exists() {
        let _ = fs::remove_file(&file_path);
    }

    // 2. ลบข้อมูลจากฐานข้อมูล
    conn.execute("DELETE FROM documents WHERE id = ?1", (id,))?;
    Ok(())
}