// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use rusqlite::Connection;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

struct Db(Mutex<Connection>);

#[derive(Serialize)]
struct Todo { id: i64, title: String }

#[tauri::command]
fn add_todo(db: State<Db>, title: String) -> Result<(), String> {
    let conn = db.0.lock().unwrap();
    conn.execute("INSERT INTO todos (title) VALUES (?1)", [&title])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn list_todos(db: State<Db>) -> Result<Vec<Todo>, String> {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT id, title FROM todos").map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok(Todo { id: r.get(0)?, title: r.get(1)? }))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
fn delete_todo(db: State<Db>, id: i64) -> Result<(), String> {
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM todos WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let conn = Connection::open(dir.join("app.db"))?;
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS todos (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL
                );",
            )?;
            app.manage(Db(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![add_todo, list_todos, delete_todo])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
