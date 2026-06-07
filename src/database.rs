use rusqlite::{Connection, Result};
use std::fs;
use std::path::Path;
use std::io;
use chrono::{Local, Datelike};

#[derive(Clone, Debug)]
pub struct DocRecord {
    pub id: i32,
    pub doc_name: String,
    pub file_name: String,
    pub file_path: String,
    pub saved_date: String,
    pub tags: String,
    pub hash: Vec<u8>,
}

pub fn init_db() -> Result<Connection> {
    let conn = Connection::open("storage.db")?;
    
    conn.execute(
        "CREATE TABLE IF NOT EXISTS documents (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            doc_name TEXT NOT NULL,
            file_name TEXT NOT NULL,
            file_path TEXT NOT NULL,
            saved_date TEXT NOT NULL,
            tags TEXT NOT NULL DEFAULT '',
            hash BLOB
        )",
        (),
    )?;

    let _ = conn.execute("ALTER TABLE documents ADD COLUMN hash BLOB", ());

    conn.execute("CREATE INDEX IF NOT EXISTS idx_doc_name ON documents(doc_name)", ())?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_saved_date ON documents(saved_date)", ())?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_hash ON documents(hash)", ())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS tags (
            name TEXT PRIMARY KEY
        )",
        (),
    )?;

    let count: i32 = conn.query_row("SELECT COUNT(*) FROM tags", (), |row| row.get(0))?;
    if count == 0 {
        let default_tags = vec!["งานด่วน", "หนังสือภายใน", "หนังสือภายนอก", "คำสั่งส่วนบุคคล"];
        for tag in default_tags {
            conn.execute("INSERT INTO tags (name) VALUES (?1)", (tag,))?;
        }
    }

    Ok(conn)
}

pub fn compute_file_hash(path: &Path) -> Result<Vec<u8>, String> {
    let mut file = fs::File::open(path).map_err(|e| format!("ไม่สามารถเปิดไฟล์ได้: {}", e))?;
    let mut hasher = blake3::Hasher::new();
    io::copy(&mut file, &mut hasher).map_err(|e| format!("อ่านไฟล์ล้มเหลว: {}", e))?;
    Ok(hasher.finalize().as_bytes().to_vec())
}

pub fn check_duplicate_count(conn: &Connection, hash: &[u8]) -> Result<i32, String> {
    if hash.is_empty() { return Ok(0); }
    let mut stmt = conn.prepare("SELECT COUNT(*) FROM documents WHERE hash = ?1").map_err(|e| e.to_string())?;
    // ใช้ rusqlite::params! เพื่อส่งค่า BLOB เข้าไปเช็คอย่างปลอดภัย
    let count: i32 = stmt.query_row(rusqlite::params![hash], |row| row.get(0)).unwrap_or(0);
    Ok(count)
}

pub fn run_maintenance(conn: &Connection) -> Result<(), String> {
    conn.execute("REINDEX", ()).map_err(|e| e.to_string())?;
    conn.execute("VACUUM", ()).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_available_tags(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT name FROM tags ORDER BY name")?;
    let tags_iter = stmt.query_map((), |row| row.get(0))?;
    let mut tags = Vec::new();
    for t in tags_iter {
        if let Ok(tag) = t { tags.push(tag); }
    }
    Ok(tags)
}

pub fn add_new_tag(conn: &Connection, tag_name: &str) -> Result<()> {
    conn.execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", (tag_name,))?;
    Ok(())
}

pub fn save_document_to_system(conn: &Connection, custom_name: &str, source_path_str: &str, tags_str: &str, hash: Vec<u8>) -> Result<(), String> {
    let now = Local::now();
    let year = now.year().to_string();
    let month = format!("{:02}", now.month());

    let folder_path = format!("./data/{}/{}", year, month);
    if !Path::new(&folder_path).exists() {
        fs::create_dir_all(&folder_path).map_err(|e| format!("Create folder failed: {e}"))?;
    }

    let source_path = Path::new(source_path_str);
    if !source_path.exists() {
        return Err("ไม่พบไฟล์ต้นทาง".to_string());
    }
    
    let extension = source_path.extension().and_then(|ext| ext.to_str()).unwrap_or("dat");
    let current_date = now.format("%Y-%m-%d").to_string();
    let current_time = now.format("%H%M%S").to_string();
    
    let new_file_name = format!("{}_{}_{}.{}", custom_name, current_date, current_time, extension);
    let target_path_str = format!("{}/{}", folder_path, new_file_name);

    fs::copy(source_path, &target_path_str).map_err(|e| format!("Copy failed: {e}"))?;

    conn.execute(
        "INSERT INTO documents (doc_name, file_name, file_path, saved_date, tags, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (custom_name, &new_file_name, &target_path_str, &current_date, tags_str, hash),
    ).map_err(|e| format!("Insert failed: {e}"))?;
    Ok(())
}

pub fn get_all_documents(conn: &Connection) -> Result<Vec<DocRecord>> {
    search_documents(conn, "", "", "", "")
}

pub fn search_documents(conn: &Connection, query_text: &str, start_date: &str, end_date: &str, filter_tag: &str) -> Result<Vec<DocRecord>> {
    let mut sql = "SELECT id, doc_name, file_name, file_path, saved_date, tags, hash FROM documents WHERE 1=1".to_string();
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
        params.push(format!("%{}%", filter_tag));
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
            hash: row.get::<_, Option<Vec<u8>>>(6).unwrap_or_default().unwrap_or_default(),
        })
    })?;

    let mut docs = Vec::new();
    for doc in doc_iter {
        if let Ok(d) = doc { docs.push(d); }
    }
    Ok(docs)
}

pub fn delete_document(conn: &Connection, id: i32, file_path_str: &str) -> Result<()> {
    if Path::new(file_path_str).exists() {
        let _ = fs::remove_file(file_path_str);
    }
    conn.execute("DELETE FROM documents WHERE id = ?1", (id,))?;
    Ok(())
}

pub fn get_documents_by_hash(conn: &Connection, hash: &[u8]) -> Result<Vec<DocRecord>> {
    // 💡 เพิ่มการตรวจสอบความปลอดภัยว่า Hash ต้องไม่ว่าง
    if hash.is_empty() {
        return Ok(Vec::new());
    }
    
    let sql = "SELECT id, doc_name, file_name, file_path, saved_date, tags, hash FROM documents WHERE hash = ?1 ORDER BY id DESC";
    let mut stmt = conn.prepare(sql)?;
    
    let doc_iter = stmt.query_map(rusqlite::params![hash], |row| {
        Ok(DocRecord {
            id: row.get(0)?,
            doc_name: row.get(1).unwrap_or_default(),
            file_name: row.get(2).unwrap_or_default(),
            file_path: row.get(3).unwrap_or_default(),
            saved_date: row.get(4).unwrap_or_default(),
            tags: row.get(5).unwrap_or_default(),
            hash: row.get::<_, Option<Vec<u8>>>(6).unwrap_or_default().unwrap_or_default(),
        })
    })?;

    let mut docs = Vec::new();
    for doc in doc_iter {
        if let Ok(d) = doc { docs.push(d); }
    }
    Ok(docs)
}