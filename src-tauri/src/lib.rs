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

/*
En rust una struct es lo mismo que una clase
el derive es para que se compilen acciones antes de lo que contiene la clase
en este caso serde::Serialize que convierte nuestra clase a JSON
*/
#[derive(serde::Serialize)]
struct Book {
    id: String,          // El UUID único (ej. "f47ac10b-...")
    title: String,       // Título extraído del .epub
    author: String,      // Autor extraído del .epub
    file_path: String,   // Ruta interna en app_data_dir/books/{id}.epub
    progress_cfi: String // Posición de lectura (empieza vacío "" al importar)
}

/*
Es una funcion auxiliar interna que solo puede ser llamada por otras funciones dentro de rust 
AppHandle es un objeto interno que Tauri crea cuando arranca, es basicamente un control remoto de la ventana y rutas
del sistema operativo de la app.

el & al inicio de tauri es para definir que se esta PRESTANDO (solo lectura) a esto, pues una funcion de rust pura no puede 
tomar control/usar esto, por motivos del lenguaje y de tauri mas bien las dos cosas.


*/
fn init_db(app: &tauri::AppHandle) -> Result<rusqlite::Connection, String>{
    //una variable que guarda la ruta de la carpeta de la app
    // app.path  es un metodo de tauri que nos permite buscar las rutas o acceder a ellas.
    // app_data_dir() le pide a ese admin la carpeta oficial donde el SO guarda los datos de la app (es decir la ruta)
    // map_err() es un traductor de errores dado en Rust no existe try/catch donde e es el error y es convertido en string para que no haya problemas por recibir un tipo de error propio del SO
    let app_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    //std Standar Library (libreria estandar) que viene incluida en rust.
    //fs (file system) modulo de sistema de archivos
    //basicamente dice std::fs de la libreria estandar de rust entra en el modulo de archivos del SO
    // create_dir_all() crea la carpeta si es que esta no existe, el dato que toma es app_dir pero solo en lectura 
    std::fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    // app_dir().join("inkwell.db") crea la ruta NO el archivo, sin importar el SO
    // como se puede ver apesar de usar app_dir no usamos & al incio porque esta es la ultimames vez que hacemos referencia a ella directamente
    let db_path = app_dir.join("inkwell.db");

    //rusqlite::Connection::open, lo que hace es abrir el archivo inkwell.db usando la ruta, si el archivo no existia lo crea
    let conn = rusqlite::Connection::open(&db_path).map_err(|e| e.to_string())?;

    // conn.execute(sql, params) lo que hace es primero ejecuta una instruccion sql en este caso la creacion de una tabla
    // en el caso de la parte de params en este caso no la ocupamos asi solo verificamos que no haya fallado con "?" de map err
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
    //ese ok devuelve la conexion lista, sin el punto y la coma significa que es la ultima expresion que actua como return
    //porque conn es lo que devuelve? simple por este parametro que es lo que acepta como return al inicio: Result<rusqlite::Connection, String>
    //y la entrega a la funcion que llamo a init_db para que la use en su codigo.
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

#[tauri::command]
fn delete_book (app: tauri::AppHandle, id: String) -> Result<(), String> {

    //primero abrimos una conexion para consultar la ruta fisica del libro
    let conn = init_db(&app)?;
    //hagi la consulta
    let file_path: String = conn
        .query_row("SELECT file_path FROM books WHERE id = ?1", [&id], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    if std::path::Path::new(&file_path).exists(){
        std::fs::remove_file(&file_path).map_err(|e| e.to_string())?;
    }
    conn.execute("DELETE FROM books WHERE id = ?1", [&id]).map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![import_book, get_books, delete_book])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
