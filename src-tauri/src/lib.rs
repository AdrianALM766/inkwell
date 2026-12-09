use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn import_book(app: tauri::AppHandle, source_path: String) -> Result<Book, String> {
    let books_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("books");
    //comando que crea la carpeta
    std::fs::create_dir_all(&books_dir).map_err(|e| e.to_string())?;

    let book_id = uuid::Uuid::new_v4().to_string();
   //construir ruta final del archivo
    let file_name = format!("{}.epub", book_id);
    let dest_path = books_dir.join(file_name);

    std::fs::copy(&source_path, &dest_path).map_err(|e| e.to_string())?;
    let doc = epub::doc::EpubDoc::new(&dest_path).map_err(|e| e.to_string())?;
    let title = doc.mdata("title").map(|m| m.value.clone()).unwrap_or_else(|| "Título desconocido".to_string());
    let author = doc.mdata("creator").map(|m| m.value.clone()).unwrap_or_else(|| "Autor desconocido".to_string());

    let book = Book {
    id: book_id,
    title,
    author,
    file_path: dest_path.to_string_lossy().to_string(),
    progress_cfi: String::new(),};


    let conn = init_db(&app)?;
    conn.execute(
        "INSERT INTO books (id, title, author, file_path, progress_cfi) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![book.id, book.title, book.author, book.file_path, book.progress_cfi],
    ).map_err(|e| e.to_string())?;

    Ok(book)
}

#[derive(serde::Serialize)]
struct Book {
    id: String,          // El UUID único (ej. "f47ac10b-...")
    title: String,       // Título extraído del .epub
    author: String,      // Autor extraído del .epub
    file_path: String,   // Ruta interna en app_data_dir/books/{id}.epub
    progress_cfi: String // Posición de lectura (empieza vacío "" al importar)
}

fn init_db(app: &tauri::AppHandle) -> Result<rusqlite::Connection, String>{
    let app_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    let db_path = app_dir.join("inkwell.db");

    let conn = rusqlite::Connection::open(&db_path).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS books (
        id TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        author TEXT NOT NULL,
        file_path TEXT NOT NULL,
        progress_cfi TEXT DEFAULT ''
    )",
    [],).map_err(|e| e.to_string())?;
    Ok(conn)
}

//lee el libro para conectarse con JS.
#[tauri::command]
fn get_books(app: tauri::AppHandle) -> Result<Vec<Book>, String> {
    let conn = init_db(&app)?;
    let mut stmt = conn.prepare("SELECT id, title, author, file_path, progress_cfi FROM books").map_err(|e| e.to_string())?;

    let book_iter = stmt
        .query_map([], |row| {
            Ok(Book {
                id: row.get(0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                file_path: row.get(3)?,
                progress_cfi: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let books: Vec<Book> = book_iter
        .collect::<Result<Vec<Book>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(books)

}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![import_book, get_books])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
