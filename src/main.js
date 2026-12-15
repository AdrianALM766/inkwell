// ============================================================================
// 1. APIS DE TAURI (Puente con el Backend en Rust)
// ============================================================================
/*
 * Al usar Vanilla JS sin empaquetador (como Vite), Tauri inyecta todas sus APIs
 * dentro del objeto global `window.__TAURI__` (habilitado mediante
 * `"withGlobalTauri": true` en `src-tauri/tauri.conf.json`).
 */

// Extraemos `invoke` de `.core` mediante desestructuración ({}) para llamar
// directamente a los comandos `#[tauri::command]` de Rust (ej. `import_book`)
// sin tener que escribir `window.__TAURI__.core.invoke(...)` cada vez.
const { invoke } = window.__TAURI__.core;

// Extraemos `open` de `.dialog` (habilitado por `tauri-plugin-dialog`) para
// pedirle al sistema operativo (Ubuntu) que abra el selector nativo de archivos.
// const { open } = window.__TAURI__.dialog;


const { open, ask } = window.__TAURI__.dialog;


// ============================================================================
// 2. REFERENCIAS AL DOM
// ============================================================================
const root = document.documentElement;

// Vistas principales y contenedores
const viewLibrary = document.getElementById('view-library');
const viewReader = document.getElementById('view-reader');
const booksGrid = document.getElementById('books-grid');
const settingsPopover = document.getElementById('settings-popover');

// Buscador
const searchBook = document.getElementById('search-input');

// Botones de navegación y gestión de libros
const btnHome = document.getElementById('btn-home');
const btnAdd = document.getElementById('btn-add');
const btnDelete = document.getElementById('btn-delete');

// Botones de configuración (temas y tamaño de fuente)
const btnSettings = document.getElementById('btn-settings');
const btnDarkTheme = document.getElementById('btn-dark-theme');
const btnLightTheme = document.getElementById('btn-light-theme');
const btnPapiroTheme = document.getElementById('btn-papiro-theme');
const btnSmallLetter = document.getElementById('btn-small-letter');
const btnBigLetter = document.getElementById('btn-big-letter');

// ============================================================================
// MENÚ CONTEXTUAL (Paso actual: solo mostrar el menú al hacer clic derecho)
// ============================================================================
const contextMenu = document.getElementById('context-menu');
const btnContextDelete = document.getElementById('btn-context-delete');
let bookToDelete = null;

booksGrid.addEventListener('contextmenu', (e) => {
  const card = e.target.closest('.book-card');
  if (!card) return; // Si no hiciste clic derecho sobre un libro, no hacemos nada

  e.preventDefault(); // Evita que salga el menú por defecto del navegador
  bookToDelete = card;
  contextMenu.style.left = `${e.clientX}px`;
  contextMenu.style.top = `${e.clientY}px`;
  contextMenu.classList.remove('hidden');
});

document.addEventListener('click', () =>{
    contextMenu.classList.add('hidden');
});

btnContextDelete.addEventListener('click', async (e) => {
  e.stopPropagation();
  if (!bookToDelete) return;

  const title = bookToDelete.textContent.trim();
  const confirmed = await ask(`¿Estás seguro de que quieres eliminar "${title}"?`, {
    title: 'Eliminar libro',
    kind: 'warning'
  });

  if (!confirmed) return;

  try {
    await invoke('delete_book', { id: bookToDelete.dataset.id });
    bookToDelete.remove();
    bookToDelete = null;
  } catch (error) {
    console.error('Error al eliminar el libro:', error);
  }
});


// ============================================================================
// 3. ESTADO INICIAL (Persistencia con localStorage)
// ============================================================================
// Recupera y aplica el último tema visual elegido por el usuario
const savedTheme = localStorage.getItem('theme');
if (savedTheme) {
  changeTheme(savedTheme);
}

// Recupera y aplica el último tamaño de letra guardado (por defecto 18px)
let fontSize = 18;
const savedFontSize = localStorage.getItem('fontSize');
if (savedFontSize) {
  fontSize = parseInt(savedFontSize, 10);
  root.style.setProperty('--reader-font-size', `${fontSize}px`);
}

loadLibrary();

// ============================================================================
// 4. FUNCIONES AUXILIARES
// ============================================================================
/**
 * Alterna entre la vista de Biblioteca y la vista de Lectura.
 * @param {'library' | 'reader'} viewName
 */
function showView(viewName) {
  if (viewName === 'reader') {
    viewLibrary.classList.add('hidden');
    viewReader.classList.remove('hidden');
  } else {
    viewLibrary.classList.remove('hidden');
    viewReader.classList.add('hidden');
  }
}

/**
 * Cambia el tema de la aplicación y lo guarda en disco.
 * @param {'light' | 'dark' | 'papiro'} newTheme
 */
function changeTheme(newTheme) {
  root.dataset.theme = newTheme;
  localStorage.setItem('theme', newTheme);
}

/**
 * Ajusta el tamaño de fuente del lector dentro de un rango legible (14px - 28px).
 * @param {number} delta - Cantidad de píxeles a sumar o restar.
 */
function changeFontSize(delta) {
  fontSize += delta;
  if (fontSize < 14) {
    fontSize = 14;
  } else if (fontSize > 28) {
    fontSize = 28;
  }
  root.style.setProperty('--reader-font-size', `${fontSize}px`);
  localStorage.setItem('fontSize', fontSize);
}

/**
 * Normaliza un texto a minúsculas, sin espacios extremos ni tildes,
 * para facilitar comparaciones en el buscador.
 * @param {string} texto
 * @returns {string}
 */
function normalizeText(texto) {
  return texto
    .toLowerCase()
    .trim()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '');
}


// ============================================================================
// 5. EVENTOS DE INTERFAZ Y COMANDOS
// ============================================================================

// --- Navegación entre vistas ---
btnHome.addEventListener('click', () => {
  showView('library');
});

// Delegación de eventos para abrir cualquier tarjeta de libro
booksGrid.addEventListener('click', (e) => {
  if (e.target.closest('.book-card')) {
    showView('reader');
  }
});

// --- Buscador en tiempo real ---
searchBook.addEventListener('input', (e) => {
  const query = normalizeText(e.target.value);
  const books = document.querySelectorAll('.book-card');

  books.forEach((book) => {
    const title = normalizeText(book.textContent);
    if (title.includes(query)) {
      book.classList.remove('hidden');
    } else {
      book.classList.add('hidden');
    }
  });
});

// --- Panel flotante de configuración, temas y fuente ---
btnSettings.addEventListener('click', () => {
  settingsPopover.classList.toggle('hidden');
});

btnDarkTheme.addEventListener('click', () => changeTheme('dark'));
btnLightTheme.addEventListener('click', () => changeTheme('light'));
btnPapiroTheme.addEventListener('click', () => changeTheme('papiro'));

btnBigLetter.addEventListener('click', () => changeFontSize(2));
btnSmallLetter.addEventListener('click', () => changeFontSize(-2));

// --- Importar libro (.epub) mediante diálogo nativo y Rust ---
btnAdd.addEventListener('click', async () => {
  try {
    // Abre el selector nativo de archivos permitiendo elegir 1 solo archivo .epub
    const selectedPath = await open({
      multiple: false,
      filters: [{ name: 'Libros EPUB', extensions: ['epub'] }]
    });

    // Si el usuario cierra la ventana sin elegir archivo, detenemos la ejecución
    if (!selectedPath) return;

    // Envía la ruta original a Rust para copiar el libro a la biblioteca interna
    const newBook = await invoke('import_book', {
      sourcePath: selectedPath
    });

    console.log('Libro copiado con éxito en:', newBook);
    renderBookCard(newBook);
  } catch (error) {
    console.error('Error al importar:', error);
  }
});


//esto se usa como datos previos para crear los libros en base a la bd que ya hicimos en rust
function renderBookCard(book){
  const card = document.createElement('article');
  card.classList.add('book-card');
  card.dataset.id = book.id;
  card.dataset.filePath = book.file_path;

  const titleEl = document.createElement('span');
  titleEl.textContent = book.title;
  card.appendChild(titleEl);
  booksGrid.appendChild(card);
}

async function loadLibrary() {
  try {
    const books = await invoke('get_books');
    books.forEach((book) => renderBookCard(book));
  } catch (error) {
    console.error('Error al cargar la biblioteca:', error);
  }

}





