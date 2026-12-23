//! Interface languages: English, Russian, Ukrainian and Spanish.
//!
//! Strings live in one table, keyed by [`T`], so a missing translation is a
//! compile error rather than a blank label.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
    Uk,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Ru, Lang::Uk, Lang::Es];

    /// The code stored in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Uk => "uk",
            Lang::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.trim().to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| code.starts_with(l.code()))
    }

    /// The language's own name, as shown in the language picker.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ru => "Русский",
            Lang::Uk => "Українська",
            Lang::Es => "Español",
        }
    }

    /// The system language when Snapt speaks it, otherwise English.
    pub fn system() -> Self {
        sys_locale::get_locale()
            .and_then(|l| Lang::from_code(&l))
            .unwrap_or(Lang::En)
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Ru,
        2 => Lang::Uk,
        3 => Lang::Es,
        _ => Lang::En,
    }
}

/// Every string in the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum T {
    // Tray
    TakeScreenshot,
    PickColor,
    ColorFormat,
    OpenFolder,
    SettingsMenu,
    About,
    Quit,
    Description,
    // Overlay
    Pen,
    Line,
    Arrow,
    Rectangle,
    General,
    Shortcuts,
    Features,
    Editor,
    EditorHint,
    ShortcutsHint,
    Ellipse,
    Number,
    Pixelate,
    Blur,
    Spotlight,
    Crop,
    Marker,
    Text,
    Color,
    Eyedropper,
    Undo,
    Close,
    Recognize,
    Recognizing,
    NoText,
    RecognizeFailed,
    OcrMissingWindows,
    OcrMissingLinux,
    Search,
    Print,
    Copy,
    Save,
    // Dialogs
    SaveTitle,
    PngImage,
    JpegImage,
    FolderTitle,
    // Browser pages
    PrintTitle,
    SearchTitle,
    SearchUploading,
    SearchFallback,
    // Settings window
    SettingsTitle,
    Language,
    SystemLanguage,
    StartAtLogin,
    PressShortcut,
    ShortcutTaken,
    ShortcutInvalid,
    Reset,
    Folder,
    Open,
    Format,
    QuickSave,
    CopyAs,
    CopyImage,
    CopyFile,
    CopyOnSelect,
    WindowOpensEditor,
    SaveOnCopy,
    OpenAfterSave,
    ReplaceSystem,
    ReplaceHintWindows,
    ReplaceHintMac,
    ReplaceHintGnome,
    ReplaceHintLinux,
    ReplaceFailed,
    ReplaceWhen,
    ReplaceAsk,
    ReplaceAuto,
    ReplaceQuestion,
    RestoreSystem,
    AutoUpdate,
    CheckNow,
    Checking,
    UpToDate,
    UpdateAvailable,
    InstallUpdate,
    Downloading,
    UpdateFailed,
    TrayUpdate,
    TrayCheckUpdates,
    TrayLatest,
    TrayCheckFailed,
    Website,
    Updates,
    Example,
    CaptureCursor,
    HintCaptureCursor,
    SecCapture,
    SecSaving,
    SecSystem,
    SecAbout,
    SubGeneral,
    SubCapture,
    SubSaving,
    SubFeatures,
    SubSystem,
    Theme,
    ThemeSystem,
    ThemeLight,
    ThemeDark,
    HintColorFormat,
    HintCopyOnSelect,
    HintWindowOpensEditor,
    HintCopyAs,
    HintQuickSave,
    HintSaveOnCopy,
    FileName,
    HintFileName,
    HistoryLimit,
    Off,
    GroupAnywhere,
    GroupInEditor,
    ResetSection,
    ResetConfirm,
    SearchSettings,
    NothingFound,
    Version,
    License,
    MoreFromAuthor,
    LevelerAbout,
    VideoGlowAbout,
    VideoDriftAbout,
    UniAbout,
    HintRecognize,
    HintScroll,
    HintRecord,
    HintPin,
    HintSearch,
    HintPrint,
    HintPicker,
    // After the shot
    FullScreen,
    RepeatArea,
    PinLast,
    Delayed,
    Seconds,
    SecondsShort,
    History,
    HistoryEmpty,
    ClearHistory,
    Pin,
    Scroll,
    ScrollHint,
    ScrollHeight,
    ScrollPage,
    ScrollPageHint,
    ScrollSelectFirst,
    ScrollTop,
    ScrollAuto,
    ScrollAutoHeight,
    ScrollLost,
    ScrollByHand,
    Record,
    RecordHint,
    RecordTime,
    RecordTitle,
    GifVideo,
    Mp4Video,
    // 3.0
    ReadQr,
    NoQr,
    HidePersonal,
    Redacting,
    NothingToHide,
    SettingsFile,
    HintSettingsFile,
    Export,
    Import,
    ImportFailed,
}

/// The current language's text for `key`.
pub fn t(key: T) -> &'static str {
    tr(current(), key)
}

pub fn tr(lang: Lang, key: T) -> &'static str {
    use Lang::*;
    use T::*;
    match (key, lang) {
        (TakeScreenshot, En) => "Take screenshot",
        (PickColor, En) => "Pick a color",
        (PickColor, Ru) => "Пипетка",
        (PickColor, Uk) => "Піпетка",
        (PickColor, Es) => "Elegir color",
        (ColorFormat, En) => "Color format",
        (ColorFormat, Ru) => "Формат цвета",
        (ColorFormat, Uk) => "Формат кольору",
        (ColorFormat, Es) => "Formato de color",
        (TakeScreenshot, Ru) => "Сделать скриншот",
        (TakeScreenshot, Uk) => "Зробити знімок екрана",
        (TakeScreenshot, Es) => "Hacer captura",
        (OpenFolder, En) => "Open screenshots folder",
        (OpenFolder, Ru) => "Открыть папку со скриншотами",
        (OpenFolder, Uk) => "Відкрити теку зі знімками",
        (OpenFolder, Es) => "Abrir carpeta de capturas",
        (SettingsMenu, En) => "Settings…",
        (SettingsMenu, Ru) => "Настройки…",
        (SettingsMenu, Uk) => "Налаштування…",
        (SettingsMenu, Es) => "Configuración…",
        (About, En) => "About Snapt",
        (About, Ru) => "О программе Snapt",
        (About, Uk) => "Про Snapt",
        (About, Es) => "Acerca de Snapt",
        (Quit, En) => "Quit Snapt",
        (Quit, Ru) => "Выйти из Snapt",
        (Quit, Uk) => "Вийти зі Snapt",
        (Quit, Es) => "Salir de Snapt",
        (Description, En) => "A fast, lightweight, open-source screenshot tool.",
        (Description, Ru) => "Быстрая, лёгкая программа для скриншотов с открытым кодом.",
        (Description, Uk) => "Швидка й легка програма для знімків екрана з відкритим кодом.",

        (Description, Es) => "Una herramienta de capturas rápida, ligera y de código abierto.",
        (Pen, En) => "Pen",
        (Pen, Ru) => "Карандаш",
        (Pen, Uk) => "Олівець",
        (Pen, Es) => "Lápiz",
        (Line, En) => "Line",
        (Line, Ru) => "Линия",
        (Line, Uk) => "Лінія",
        (Line, Es) => "Línea",
        (Arrow, En) => "Arrow",
        (Arrow, Ru) => "Стрелка",
        (Arrow, Uk) => "Стрілка",
        (Arrow, Es) => "Flecha",
        (General, En) => "General",
        (General, Ru) => "Основные",
        (General, Uk) => "Основні",
        (General, Es) => "General",
        (Shortcuts, En) => "Shortcuts",
        (Shortcuts, Ru) => "Клавиши",
        (Shortcuts, Uk) => "Клавіші",
        (Shortcuts, Es) => "Atajos",
        (Features, En) => "Features",
        (Features, Ru) => "Функции",
        (Features, Uk) => "Функції",
        (Features, Es) => "Funciones",
        (Editor, En) => "Editor",
        (Editor, Ru) => "Редактор",
        (Editor, Uk) => "Редактор",
        (Editor, Es) => "Editor",
        (EditorHint, En) => "Turned-off tools leave the toolbar and their keys stop working.",
        (EditorHint, Ru) => "Выключенные инструменты пропадают с панели, их клавиши не работают.",
        (EditorHint, Uk) => "Вимкнені інструменти зникають з панелі, їхні клавіші не працюють.",
        (EditorHint, Es) => {
            "Las herramientas desactivadas salen de la barra y sus teclas dejan de funcionar."
        }
        (ShortcutsHint, En) => "Click a field and press the keys. Backspace clears it.",
        (ShortcutsHint, Ru) => "Нажмите на поле и затем на клавиши. Backspace очищает.",
        (ShortcutsHint, Uk) => "Натисніть на поле, а потім на клавіші. Backspace очищає.",
        (ShortcutsHint, Es) => "Haz clic en un campo y pulsa las teclas. Backspace lo borra.",
        (Rectangle, En) => "Rectangle",
        (Rectangle, Ru) => "Прямоугольник",
        (Rectangle, Uk) => "Прямокутник",
        (Rectangle, Es) => "Rectángulo",
        (Ellipse, En) => "Ellipse",
        (Ellipse, Ru) => "Эллипс",
        (Ellipse, Uk) => "Еліпс",
        (Ellipse, Es) => "Elipse",
        (Number, En) => "Numbered step",
        (Number, Ru) => "Нумерация",
        (Number, Uk) => "Нумерація",
        (Number, Es) => "Numeración",
        (Pixelate, En) => "Pixelate",
        (Pixelate, Ru) => "Пикселизация",
        (Pixelate, Uk) => "Пікселізація",
        (Pixelate, Es) => "Pixelar",
        (Blur, En) => "Blur",
        (Blur, Ru) => "Размытие",
        (Blur, Uk) => "Розмиття",
        (Blur, Es) => "Desenfocar",
        (Spotlight, En) => "Spotlight",
        (Spotlight, Ru) => "Прожектор",
        (Spotlight, Uk) => "Прожектор",
        (Spotlight, Es) => "Foco",
        (Crop, En) => "Crop",
        (Crop, Ru) => "Обрезать",
        (Crop, Uk) => "Обрізати",
        (Crop, Es) => "Recortar",
        (Marker, En) => "Marker",
        (Marker, Ru) => "Маркер",
        (Marker, Uk) => "Маркер",
        (Marker, Es) => "Marcador",
        (Text, En) => "Text",
        (Text, Ru) => "Текст",
        (Text, Uk) => "Текст",
        (Text, Es) => "Texto",
        (Color, En) => "Color",
        (Color, Ru) => "Цвет",
        (Color, Uk) => "Колір",
        (Color, Es) => "Color",
        (Eyedropper, En) => "Pick a color from the screen",
        (Eyedropper, Ru) => "Взять цвет с экрана",
        (Eyedropper, Uk) => "Взяти колір з екрана",
        (Eyedropper, Es) => "Elegir color de la pantalla",
        (Recognize, En) => "Copy text",
        (Recognize, Ru) => "Копировать текст",
        (Recognize, Uk) => "Копіювати текст",
        (Recognize, Es) => "Copiar texto",
        (Recognizing, En) => "Recognizing text…",
        (Recognizing, Ru) => "Распознаём текст…",
        (Recognizing, Uk) => "Розпізнаємо текст…",
        (Recognizing, Es) => "Reconociendo texto…",
        (NoText, En) => "No text found in the selection.",
        (NoText, Ru) => "В выделенной области нет текста.",
        (NoText, Uk) => "У виділеній області немає тексту.",
        (NoText, Es) => "No se encontró texto en la selección.",
        (RecognizeFailed, En) => "Could not recognize the text.",
        (RecognizeFailed, Ru) => "Не удалось распознать текст.",
        (RecognizeFailed, Uk) => "Не вдалося розпізнати текст.",
        (RecognizeFailed, Es) => "No se pudo reconocer el texto.",
        (OcrMissingWindows, En) => {
            "Add a language with text recognition in Windows Settings, Time & language."
        }
        (OcrMissingWindows, Ru) => {
            "Добавьте язык с распознаванием текста в Параметрах Windows, «Время и язык»."
        }
        (OcrMissingWindows, Uk) => {
            "Додайте мову з розпізнаванням тексту в Параметрах Windows, «Час і мова»."
        }
        (OcrMissingWindows, Es) => {
            "Añade un idioma con reconocimiento de texto en Configuración de Windows, Hora e idioma."
        }
        (OcrMissingLinux, En) => {
            "Install tesseract-ocr (and tesseract-ocr-rus, -ukr) to recognize text."
        }
        (OcrMissingLinux, Ru) => {
            "Установите tesseract-ocr (и tesseract-ocr-rus, -ukr) для распознавания текста."
        }
        (OcrMissingLinux, Uk) => {
            "Встановіть tesseract-ocr (і tesseract-ocr-rus, -ukr) для розпізнавання тексту."
        }
        (OcrMissingLinux, Es) => {
            "Instala tesseract-ocr (y tesseract-ocr-rus, -ukr) para reconocer texto."
        }
        (Undo, En) => "Undo",
        (Undo, Ru) => "Отменить",
        (Undo, Uk) => "Скасувати",
        (Undo, Es) => "Deshacer",
        (Close, En) => "Close",
        (Close, Ru) => "Закрыть",
        (Close, Uk) => "Закрити",
        (Close, Es) => "Cerrar",
        (Search, En) => "Search for similar images",
        (Search, Ru) => "Найти похожие изображения",
        (Search, Uk) => "Знайти схожі зображення",
        (Search, Es) => "Buscar imágenes similares",
        (Print, En) => "Print",
        (Print, Ru) => "Печать",
        (Print, Uk) => "Друк",
        (Print, Es) => "Imprimir",
        (Copy, En) => "Copy",
        (Copy, Ru) => "Копировать",
        (Copy, Uk) => "Копіювати",
        (Copy, Es) => "Copiar",
        (Save, En) => "Save",
        (Save, Ru) => "Сохранить",
        (Save, Uk) => "Зберегти",

        (Save, Es) => "Guardar",
        (SaveTitle, En) => "Save screenshot",
        (SaveTitle, Ru) => "Сохранить скриншот",
        (SaveTitle, Uk) => "Зберегти знімок",
        (SaveTitle, Es) => "Guardar captura",
        (PngImage, En) => "PNG image",
        (PngImage, Ru) => "Изображение PNG",
        (PngImage, Uk) => "Зображення PNG",
        (PngImage, Es) => "Imagen PNG",
        (JpegImage, En) => "JPEG image",
        (JpegImage, Ru) => "Изображение JPEG",
        (JpegImage, Uk) => "Зображення JPEG",
        (JpegImage, Es) => "Imagen JPEG",
        (FolderTitle, En) => "Screenshots folder",
        (FolderTitle, Ru) => "Папка для скриншотов",
        (FolderTitle, Uk) => "Тека для знімків",

        (FolderTitle, Es) => "Carpeta de capturas",
        (PrintTitle, En) => "Print screenshot",
        (PrintTitle, Ru) => "Печать скриншота",
        (PrintTitle, Uk) => "Друк знімка",
        (PrintTitle, Es) => "Imprimir captura",
        (SearchTitle, En) => "Search for similar images",
        (SearchTitle, Ru) => "Поиск похожих изображений",
        (SearchTitle, Uk) => "Пошук схожих зображень",
        (SearchTitle, Es) => "Buscar imágenes similares",
        (SearchUploading, En) => "Uploading to Google Lens…",
        (SearchUploading, Ru) => "Загружаем в Google Объектив…",
        (SearchUploading, Uk) => "Завантажуємо в Google Об'єктив…",
        (SearchUploading, Es) => "Subiendo a Google Lens…",
        (SearchFallback, En) => {
            "If nothing happens, open Google Lens and paste the screenshot: it is on the clipboard."
        }
        (SearchFallback, Ru) => {
            "Если ничего не происходит, откройте Google Объектив и вставьте скриншот: он в буфере обмена."
        }
        (SearchFallback, Uk) => {
            "Якщо нічого не відбувається, відкрийте Google Об'єктив і вставте знімок: він у буфері обміну."
        }

        (SearchFallback, Es) => {
            "Si no pasa nada, abre Google Lens y pega la captura: está en el portapapeles."
        }
        (SettingsTitle, En) => "Snapt settings",
        (SettingsTitle, Ru) => "Настройки Snapt",
        (SettingsTitle, Uk) => "Налаштування Snapt",
        (SettingsTitle, Es) => "Configuración de Snapt",
        (Language, En) => "Language",
        (Language, Ru) => "Язык",
        (Language, Uk) => "Мова",
        (Language, Es) => "Idioma",
        (SystemLanguage, En) => "System",
        (SystemLanguage, Ru) => "Системный",
        (SystemLanguage, Uk) => "Системна",
        (SystemLanguage, Es) => "Sistema",
        (StartAtLogin, En) => "Start at login",
        (StartAtLogin, Ru) => "Запускать при входе в систему",
        (StartAtLogin, Uk) => "Запускати під час входу",
        (StartAtLogin, Es) => "Abrir al iniciar sesión",
        (PressShortcut, En) => "Press a shortcut…",
        (PressShortcut, Ru) => "Нажмите сочетание…",
        (PressShortcut, Uk) => "Натисніть сполучення…",
        (PressShortcut, Es) => "Pulsa un atajo…",
        (ShortcutTaken, En) => "This shortcut is taken by another app.",
        (ShortcutTaken, Ru) => "Это сочетание занято другой программой.",
        (ShortcutTaken, Uk) => "Це сполучення зайняте іншою програмою.",
        (ShortcutTaken, Es) => "Este atajo lo usa otra aplicación.",
        (ShortcutInvalid, En) => "Use a key with Ctrl, Alt or Shift, or PrtSc or F1–F12.",
        (ShortcutInvalid, Ru) => {
            "Используйте клавишу с Ctrl, Alt или Shift, либо PrtSc или F1–F12."
        }
        (ShortcutInvalid, Uk) => "Використайте клавішу з Ctrl, Alt чи Shift, або PrtSc чи F1–F12.",
        (ShortcutInvalid, Es) => "Usa una tecla con Ctrl, Alt o Shift, o PrtSc o F1–F12.",
        (Reset, En) => "Reset",
        (Reset, Ru) => "Сбросить",
        (Reset, Uk) => "Скинути",
        (Reset, Es) => "Restablecer",
        (Folder, En) => "Folder",
        (Folder, Ru) => "Папка",
        (Folder, Uk) => "Тека",
        (Folder, Es) => "Carpeta",
        (Open, En) => "Open",
        (Open, Ru) => "Открыть",
        (Open, Uk) => "Відкрити",
        (Open, Es) => "Abrir",
        (Format, En) => "Format",
        (Format, Ru) => "Формат",
        (Format, Uk) => "Формат",
        (Format, Es) => "Formato",
        (QuickSave, En) => "Save without asking",
        (QuickSave, Ru) => "Сохранять без вопросов",
        (QuickSave, Uk) => "Зберігати без запитань",
        (QuickSave, Es) => "Guardar sin preguntar",
        (CopyAs, En) => "Copy as",
        (CopyAs, Ru) => "Копировать как",
        (CopyAs, Uk) => "Копіювати як",
        (CopyAs, Es) => "Copiar como",
        (CopyImage, En) => "Image",
        (CopyImage, Ru) => "Картинку",
        (CopyImage, Uk) => "Зображення",
        (CopyImage, Es) => "Imagen",
        (CopyFile, En) => "File",
        (CopyFile, Ru) => "Файл",
        (CopyFile, Uk) => "Файл",
        (CopyFile, Es) => "Archivo",
        (CopyOnSelect, En) => "Copy right after selecting",
        (CopyOnSelect, Ru) => "Копировать сразу после выделения",
        (CopyOnSelect, Uk) => "Копіювати одразу після виділення",
        (CopyOnSelect, Es) => "Copiar justo al seleccionar",
        (WindowOpensEditor, En) => "Clicking a window opens the editor",
        (WindowOpensEditor, Ru) => "Клик по окну открывает редактор",
        (WindowOpensEditor, Uk) => "Клік по вікну відкриває редактор",
        (WindowOpensEditor, Es) => "Clic en una ventana abre el editor",
        (SaveOnCopy, En) => "Also save what I copy",
        (SaveOnCopy, Ru) => "Сохранять и скопированное",
        (SaveOnCopy, Uk) => "Зберігати й скопійоване",
        (SaveOnCopy, Es) => "Guardar también lo copiado",
        (OpenAfterSave, En) => "Open the file after saving",
        (OpenAfterSave, Ru) => "Открывать файл после сохранения",
        (OpenAfterSave, Uk) => "Відкривати файл після збереження",
        (OpenAfterSave, Es) => "Abrir el archivo tras guardar",
        (ReplaceSystem, En) => "Replace system screenshots",
        (ReplaceSystem, Ru) => "Заменить системные скриншоты",
        (ReplaceSystem, Uk) => "Замінити системні знімки",
        (ReplaceSystem, Es) => "Reemplazar capturas del sistema",
        (ReplaceHintWindows, En) => {
            "PrtSc and Win+Shift+S open Snapt. Windows asks you to confirm Snapt for screenshot links."
        }
        (ReplaceHintWindows, Ru) => {
            "PrtSc и Win+Shift+S открывают Snapt. Для ссылок на скриншоты Windows попросит подтвердить выбор."
        }
        (ReplaceHintWindows, Uk) => {
            "PrtSc і Win+Shift+S відкривають Snapt. Для посилань на знімки Windows попросить підтвердити вибір."
        }
        (ReplaceHintWindows, Es) => {
            "PrtSc y Win+Shift+S abren Snapt. Windows pedirá confirmar Snapt para los enlaces de capturas."
        }
        (ReplaceHintMac, En) => {
            "Turn off Screenshots in Keyboard Shortcuts, then set Snapt to Cmd+Shift+3, 4 or 5."
        }
        (ReplaceHintMac, Ru) => {
            "Отключите «Снимки экрана» в сочетаниях клавиш, затем задайте Snapt Cmd+Shift+3, 4 или 5."
        }
        (ReplaceHintMac, Uk) => {
            "Вимкніть «Знімки екрана» в сполученнях клавіш, потім задайте Snapt Cmd+Shift+3, 4 або 5."
        }
        (ReplaceHintMac, Es) => {
            "Desactiva Capturas de pantalla en Atajos de teclado y asigna a Snapt Cmd+Shift+3, 4 o 5."
        }
        (ReplaceHintGnome, En) => {
            "The shortcut opens Snapt instead of GNOME Screenshot, on Wayland too."
        }
        (ReplaceHintGnome, Ru) => {
            "Сочетание открывает Snapt вместо скриншотов GNOME, в том числе на Wayland."
        }
        (ReplaceHintGnome, Uk) => {
            "Сполучення відкриває Snapt замість знімків GNOME, зокрема на Wayland."
        }
        (ReplaceHintGnome, Es) => {
            "El atajo abre Snapt en lugar de Capturas de GNOME, también en Wayland."
        }
        (ReplaceHintLinux, En) => {
            "Turn off PrtSc in your desktop's keyboard settings and bind it to snapt --capture."
        }
        (ReplaceHintLinux, Ru) => {
            "Отключите PrtSc в настройках клавиатуры и назначьте на него snapt --capture."
        }
        (ReplaceHintLinux, Uk) => {
            "Вимкніть PrtSc у налаштуваннях клавіатури й призначте на нього snapt --capture."
        }
        (ReplaceHintLinux, Es) => {
            "Desactiva PrtSc en los ajustes de teclado de tu escritorio y asígnalo a snapt --capture."
        }
        (ReplaceFailed, En) => "Could not change the system setting.",
        (ReplaceFailed, Ru) => "Не удалось изменить системную настройку.",
        (ReplaceFailed, Uk) => "Не вдалося змінити системне налаштування.",
        (ReplaceFailed, Es) => "No se pudo cambiar la configuración del sistema.",
        (ReplaceWhen, En) => "When Windows takes it back",
        (ReplaceWhen, Ru) => "Если Windows вернёт своё",
        (ReplaceWhen, Uk) => "Якщо Windows поверне своє",
        (ReplaceWhen, Es) => "Cuando Windows lo recupere",
        (ReplaceAsk, En) => "Ask",
        (ReplaceAsk, Ru) => "Спросить",
        (ReplaceAsk, Uk) => "Запитати",
        (ReplaceAsk, Es) => "Preguntar",
        (ReplaceAuto, En) => "Replace",
        (ReplaceAuto, Ru) => "Заменить",
        (ReplaceAuto, Uk) => "Замінити",
        (ReplaceAuto, Es) => "Reemplazar",
        (RestoreSystem, En) => "Restore the Windows defaults",
        (RestoreSystem, Ru) => "Вернуть стандартные настройки Windows",
        (RestoreSystem, Uk) => "Повернути стандартні налаштування Windows",
        (RestoreSystem, Es) => "Restaurar los valores predeterminados de Windows",
        (ReplaceQuestion, En) => {
            "Open Snapt instead of the Snipping Tool on PrtSc and Win+Shift+S?\n\nWindows will then show its default apps page: pick Snapt for the screenshot links there. You can switch back any time in Snapt's settings."
        }
        (ReplaceQuestion, Ru) => {
            "Открывать Snapt вместо «Ножниц» по PrtSc и Win+Shift+S?\n\nЗатем Windows покажет страницу приложений по умолчанию: выберите там Snapt для ссылок на скриншоты. Вернуть «Ножницы» можно в любой момент в настройках Snapt."
        }
        (ReplaceQuestion, Uk) => {
            "Відкривати Snapt замість «Ножиць» за PrtSc і Win+Shift+S?\n\nПотім Windows покаже сторінку програм за замовчуванням: виберіть там Snapt для посилань на знімки. Повернути «Ножиці» можна будь-коли в налаштуваннях Snapt."
        }
        (ReplaceQuestion, Es) => {
            "¿Abrir Snapt en lugar de la Herramienta de recorte con PrtSc y Win+Shift+S?\n\nWindows mostrará luego la página de aplicaciones predeterminadas: elige allí Snapt para los enlaces de capturas. Puedes volver a cambiarlo cuando quieras en la configuración de Snapt."
        }
        (AutoUpdate, En) => "Check for updates",
        (AutoUpdate, Ru) => "Проверять обновления",
        (AutoUpdate, Uk) => "Перевіряти оновлення",
        (AutoUpdate, Es) => "Buscar actualizaciones",
        (CheckNow, En) => "Check now",
        (CheckNow, Ru) => "Проверить",
        (CheckNow, Uk) => "Перевірити",
        (CheckNow, Es) => "Comprobar ahora",
        (Checking, En) => "Checking…",
        (Checking, Ru) => "Проверяем…",
        (Checking, Uk) => "Перевіряємо…",
        (Checking, Es) => "Comprobando…",
        (UpToDate, En) => "You have the latest version.",
        (UpToDate, Ru) => "У вас последняя версия.",
        (UpToDate, Uk) => "У вас остання версія.",
        (UpToDate, Es) => "Tienes la última versión.",
        (UpdateAvailable, En) => "Snapt {} is available.",
        (UpdateAvailable, Ru) => "Доступна версия Snapt {}.",
        (UpdateAvailable, Uk) => "Доступна версія Snapt {}.",
        (UpdateAvailable, Es) => "Snapt {} ya está disponible.",
        (InstallUpdate, En) => "Update",
        (InstallUpdate, Ru) => "Обновить",
        (InstallUpdate, Uk) => "Оновити",
        (InstallUpdate, Es) => "Actualizar",
        (Downloading, En) => "Downloading the update…",
        (Downloading, Ru) => "Скачиваем обновление…",
        (Downloading, Uk) => "Завантажуємо оновлення…",
        (Downloading, Es) => "Descargando la actualización…",
        (UpdateFailed, En) => "Could not reach GitHub. Try again later.",
        (UpdateFailed, Ru) => "Не удалось связаться с GitHub. Попробуйте позже.",
        (UpdateFailed, Uk) => "Не вдалося зв'язатися з GitHub. Спробуйте пізніше.",
        (UpdateFailed, Es) => "No se pudo conectar con GitHub. Inténtalo más tarde.",
        (TrayUpdate, En) => "Update to Snapt {}",
        (TrayUpdate, Ru) => "Обновить до Snapt {}",
        (TrayUpdate, Uk) => "Оновити до Snapt {}",
        (TrayUpdate, Es) => "Actualizar a Snapt {}",
        (TrayCheckUpdates, En) => "Check for updates",
        (TrayCheckUpdates, Ru) => "Проверить обновления",
        (TrayCheckUpdates, Uk) => "Перевірити оновлення",
        (TrayCheckUpdates, Es) => "Buscar actualizaciones",
        (TrayLatest, En) => "Latest version installed",
        (TrayLatest, Ru) => "Установлена последняя версия",
        (TrayLatest, Uk) => "Встановлено останню версію",
        (TrayLatest, Es) => "Última versión instalada",
        (TrayCheckFailed, En) => "Update check failed",
        (TrayCheckFailed, Ru) => "Не удалось проверить обновления",
        (TrayCheckFailed, Uk) => "Не вдалося перевірити оновлення",
        (TrayCheckFailed, Es) => "Falló la comprobación de actualizaciones",
        (Website, En) => "Website",
        (Website, Ru) => "Сайт",
        (Website, Uk) => "Сайт",
        (Website, Es) => "Sitio web",
        (CaptureCursor, En) => "Show the mouse pointer",
        (CaptureCursor, Ru) => "Показывать указатель мыши",
        (CaptureCursor, Uk) => "Показувати вказівник миші",
        (CaptureCursor, Es) => "Mostrar el puntero del ratón",
        (HintCaptureCursor, En) => "Draws the pointer on screenshots. Not on Wayland.",
        (HintCaptureCursor, Ru) => "Рисует указатель на скриншотах. На Wayland недоступно.",
        (HintCaptureCursor, Uk) => "Малює вказівник на знімках. На Wayland недоступно.",
        (HintCaptureCursor, Es) => "Dibuja el puntero en las capturas. No en Wayland.",
        (Updates, En) => "Updates",
        (Updates, Ru) => "Обновления",
        (Updates, Uk) => "Оновлення",
        (Updates, Es) => "Actualizaciones",
        (Example, En) => "Example: {}",
        (Example, Ru) => "Пример: {}",
        (Example, Uk) => "Приклад: {}",
        (Example, Es) => "Ejemplo: {}",
        (SecCapture, En) => "Capture",
        (SecCapture, Ru) => "Захват",
        (SecCapture, Uk) => "Захоплення",
        (SecCapture, Es) => "Captura",
        (SecSaving, En) => "Copy & save",
        (SecSaving, Ru) => "Сохранение",
        (SecSaving, Uk) => "Збереження",
        (SecSaving, Es) => "Copiar y guardar",
        (SecSystem, En) => "System",
        (SecSystem, Ru) => "Система",
        (SecSystem, Uk) => "Система",
        (SecSystem, Es) => "Sistema",
        (SecAbout, En) => "About",
        (SecAbout, Ru) => "О программе",
        (SecAbout, Uk) => "Про програму",
        (SecAbout, Es) => "Acerca de",
        (SubGeneral, En) => "Language, look and start-up.",
        (SubGeneral, Ru) => "Язык, внешний вид и запуск.",
        (SubGeneral, Uk) => "Мова, вигляд і запуск.",
        (SubGeneral, Es) => "Idioma, aspecto e inicio.",
        (SubCapture, En) => "What happens when you select an area.",
        (SubCapture, Ru) => "Что происходит, когда вы выделяете область.",
        (SubCapture, Uk) => "Що відбувається, коли ви виділяєте область.",
        (SubCapture, Es) => "Qué pasa al seleccionar un área.",
        (SubSaving, En) => "Where shots go and how they are copied.",
        (SubSaving, Ru) => "Куда попадают скриншоты и как они копируются.",
        (SubSaving, Uk) => "Куди потрапляють знімки і як вони копіюються.",
        (SubSaving, Es) => "Dónde van las capturas y cómo se copian.",
        (SubFeatures, En) => "Extra actions on the editor toolbar.",
        (SubFeatures, Ru) => "Дополнительные действия на панели редактора.",
        (SubFeatures, Uk) => "Додаткові дії на панелі редактора.",
        (SubFeatures, Es) => "Acciones extra en la barra del editor.",
        (SubSystem, En) => "Who answers PrtSc and the system screenshot keys.",
        (SubSystem, Ru) => "Кто отвечает на PrtSc и системные клавиши скриншотов.",
        (SubSystem, Uk) => "Хто відповідає на PrtSc і системні клавіші знімків.",
        (SubSystem, Es) => "Quién responde a PrtSc y a las teclas de captura del sistema.",
        (Theme, En) => "Theme",
        (Theme, Ru) => "Тема",
        (Theme, Uk) => "Тема",
        (Theme, Es) => "Tema",
        (ThemeSystem, En) => "System",
        (ThemeSystem, Ru) => "Системная",
        (ThemeSystem, Uk) => "Системна",
        (ThemeSystem, Es) => "Sistema",
        (ThemeLight, En) => "Light",
        (ThemeLight, Ru) => "Светлая",
        (ThemeLight, Uk) => "Світла",
        (ThemeLight, Es) => "Claro",
        (ThemeDark, En) => "Dark",
        (ThemeDark, Ru) => "Тёмная",
        (ThemeDark, Uk) => "Темна",
        (ThemeDark, Es) => "Oscuro",
        (HintColorFormat, En) => "How the color picker copies a color.",
        (HintColorFormat, Ru) => "Как пипетка копирует цвет.",
        (HintColorFormat, Uk) => "Як піпетка копіює колір.",
        (HintColorFormat, Es) => "Cómo copia un color el cuentagotas.",
        (HintCopyOnSelect, En) => {
            "No editor: the area goes to the clipboard as soon as you let go."
        }
        (HintCopyOnSelect, Ru) => {
            "Без редактора: область копируется, как только вы отпустите мышь."
        }
        (HintCopyOnSelect, Uk) => "Без редактора: область копіюється, щойно ви відпустите мишу.",
        (HintCopyOnSelect, Es) => "Sin editor: el área pasa al portapapeles en cuanto sueltas.",
        (HintWindowOpensEditor, En) => "Works while copying right after selecting is on.",
        (HintWindowOpensEditor, Ru) => {
            "Работает, когда включено копирование сразу после выделения."
        }
        (HintWindowOpensEditor, Uk) => "Працює, коли ввімкнено копіювання одразу після виділення.",
        (HintWindowOpensEditor, Es) => "Funciona si «Copiar justo al seleccionar» está activado.",
        (HintCopyAs, En) => "A file can be pasted into a folder or a chat as a file.",
        (HintCopyAs, Ru) => "Файл можно вставить в папку или в чат как файл.",
        (HintCopyAs, Uk) => "Файл можна вставити в теку або в чат як файл.",
        (HintCopyAs, Es) => "Un archivo se puede pegar en una carpeta o un chat como archivo.",
        (HintQuickSave, En) => "Saving goes straight into the folder, without a dialog.",
        (HintQuickSave, Ru) => "Сохранение сразу в папку, без окна выбора.",
        (HintQuickSave, Uk) => "Збереження одразу в теку, без вікна вибору.",
        (HintQuickSave, Es) => "Guardado directo en la carpeta, sin diálogo.",
        (HintSaveOnCopy, En) => "Copied shots land in the folder too.",
        (HintSaveOnCopy, Ru) => "Скопированные скриншоты тоже попадают в папку.",
        (HintSaveOnCopy, Uk) => "Скопійовані знімки теж потрапляють у теку.",
        (HintSaveOnCopy, Es) => "Las capturas copiadas también acaban en la carpeta.",
        (FileName, En) => "File name",
        (FileName, Ru) => "Имя файла",
        (FileName, Uk) => "Ім'я файлу",
        (FileName, Es) => "Nombre de archivo",
        (HintFileName, En) => {
            "%Y year, %m month, %d day, %H hour, %M minute, %S second. Enter applies."
        }
        (HintFileName, Ru) => {
            "%Y год, %m месяц, %d день, %H час, %M минута, %S секунда. Enter применяет."
        }
        (HintFileName, Uk) => {
            "%Y рік, %m місяць, %d день, %H година, %M хвилина, %S секунда. Enter застосовує."
        }
        (HintFileName, Es) => {
            "%Y año, %m mes, %d día, %H hora, %M minuto, %S segundo. Enter aplica."
        }
        (HistoryLimit, En) => "Recent shots in the tray",
        (HistoryLimit, Ru) => "Последние скриншоты в трее",
        (HistoryLimit, Uk) => "Останні знімки в треї",
        (HistoryLimit, Es) => "Recientes en la bandeja",
        (Off, En) => "Off",
        (Off, Ru) => "Выкл",
        (Off, Uk) => "Вимк",
        (Off, Es) => "Nunca",
        (GroupAnywhere, En) => "Anywhere",
        (GroupAnywhere, Ru) => "В любом месте",
        (GroupAnywhere, Uk) => "Будь-де",
        (GroupAnywhere, Es) => "En cualquier lugar",
        (GroupInEditor, En) => "In the editor",
        (GroupInEditor, Ru) => "В редакторе",
        (GroupInEditor, Uk) => "У редакторі",
        (GroupInEditor, Es) => "En el editor",
        (ResetSection, En) => "Reset this section",
        (ResetSection, Ru) => "Сбросить раздел",
        (ResetSection, Uk) => "Скинути розділ",
        (ResetSection, Es) => "Restablecer esta sección",
        (ResetConfirm, En) => "Click again to reset",
        (ResetConfirm, Ru) => "Нажмите ещё раз для сброса",
        (ResetConfirm, Uk) => "Натисніть ще раз, щоб скинути",
        (ResetConfirm, Es) => "Haz clic otra vez para restablecer",
        (SearchSettings, En) => "Search",
        (SearchSettings, Ru) => "Поиск",
        (SearchSettings, Uk) => "Пошук",
        (SearchSettings, Es) => "Buscar",
        (NothingFound, En) => "Nothing found.",
        (NothingFound, Ru) => "Ничего не найдено.",
        (NothingFound, Uk) => "Нічого не знайдено.",
        (NothingFound, Es) => "No se encontró nada.",
        (Version, En) => "Version {}",
        (Version, Ru) => "Версия {}",
        (Version, Uk) => "Версія {}",
        (Version, Es) => "Versión {}",
        (License, En) => "Free and open source, MIT license.",
        (License, Ru) => "Бесплатно и с открытым кодом, лицензия MIT.",
        (License, Uk) => "Безкоштовно й з відкритим кодом, ліцензія MIT.",
        (License, Es) => "Gratis y de código abierto, licencia MIT.",
        (VideoDriftAbout, En) => "Floating video, subtitles and saved playback positions.",
        (VideoDriftAbout, Ru) => "Плавающее видео, субтитры и сохранение позиции.",
        (VideoDriftAbout, Uk) => "Плаваюче відео, субтитри й збереження позиції.",
        (VideoDriftAbout, Es) => {
            "Video flotante, subtítulos y posiciones de reproducción guardadas."
        }
        (UniAbout, En) => "Your home server in Telegram.",
        (UniAbout, Ru) => "Домашний сервер в Telegram.",
        (UniAbout, Uk) => "Домашній сервер у Telegram.",
        (UniAbout, Es) => "Tu servidor doméstico en Telegram.",
        (MoreFromAuthor, En) => "More from the author",
        (MoreFromAuthor, Ru) => "Другие проекты автора",
        (MoreFromAuthor, Uk) => "Інші проєкти автора",
        (MoreFromAuthor, Es) => "Más del autor",
        (LevelerAbout, En) => "Evens out the loudness of any video.",
        (LevelerAbout, Ru) => "Выравнивает громкость любого видео.",
        (LevelerAbout, Uk) => "Вирівнює гучність будь-якого відео.",
        (LevelerAbout, Es) => "Iguala el volumen de cualquier video.",
        (VideoGlowAbout, En) => "Soft light around any video, like a strip behind a TV.",
        (VideoGlowAbout, Ru) => "Подсветка вокруг видео, как лента за телевизором.",
        (VideoGlowAbout, Uk) => "Підсвітка навколо відео, як стрічка за телевізором.",
        (VideoGlowAbout, Es) => {
            "Luz suave alrededor de cualquier video, como una tira detrás de una TV."
        }
        (HintRecognize, En) => "Copies the text in the area.",
        (HintRecognize, Ru) => "Копирует текст из области.",
        (HintRecognize, Uk) => "Копіює текст з області.",
        (HintRecognize, Es) => "Copia el texto del área.",
        (HintScroll, En) => "Captures a long page by scrolling.",
        (HintScroll, Ru) => "Снимает длинную страницу с прокруткой.",
        (HintScroll, Uk) => "Знімає довгу сторінку з прокручуванням.",
        (HintScroll, Es) => "Captura una página larga desplazándola.",
        (HintRecord, En) => "Records the area as GIF or MP4.",
        (HintRecord, Ru) => "Записывает область в GIF или MP4.",
        (HintRecord, Uk) => "Записує область у GIF або MP4.",
        (HintRecord, Es) => "Graba el área como GIF o MP4.",
        (HintPin, En) => "Keeps the shot on top of other windows.",
        (HintPin, Ru) => "Закрепляет скриншот поверх окон.",
        (HintPin, Uk) => "Закріплює знімок поверх вікон.",
        (HintPin, Es) => "Mantiene la captura sobre las demás ventanas.",
        (HintSearch, En) => "Looks for similar images on the web.",
        (HintSearch, Ru) => "Ищет похожие картинки в интернете.",
        (HintSearch, Uk) => "Шукає схожі зображення в інтернеті.",
        (HintSearch, Es) => "Busca imágenes similares en la web.",
        (HintPrint, En) => "Prints the shot.",
        (HintPrint, Ru) => "Печатает скриншот.",
        (HintPrint, Uk) => "Друкує знімок.",
        (HintPrint, Es) => "Imprime la captura.",
        (HintPicker, En) => "Picks a color anywhere on the screen.",
        (HintPicker, Ru) => "Берёт цвет с любого места экрана.",
        (HintPicker, Uk) => "Бере колір з будь-якого місця екрана.",

        (HintPicker, Es) => "Elige un color de cualquier parte de la pantalla.",
        (FullScreen, En) => "Copy full screen",
        (FullScreen, Ru) => "Скопировать весь экран",
        (FullScreen, Uk) => "Скопіювати весь екран",
        (FullScreen, Es) => "Copiar pantalla completa",
        (RepeatArea, En) => "Repeat last area",
        (RepeatArea, Ru) => "Повторить прошлую область",
        (RepeatArea, Uk) => "Повторити минулу область",
        (RepeatArea, Es) => "Repetir última área",
        (PinLast, En) => "Pin last screenshot",
        (PinLast, Ru) => "Закрепить последний снимок",
        (PinLast, Uk) => "Закріпити останній знімок",
        (PinLast, Es) => "Fijar última captura",
        (Delayed, En) => "Screenshot with delay",
        (Delayed, Ru) => "Скриншот с задержкой",
        (Delayed, Uk) => "Знімок із затримкою",
        (Delayed, Es) => "Captura con retardo",
        (Seconds, En) => "In {} seconds",
        (Seconds, Ru) => "Через {} с",
        (Seconds, Uk) => "Через {} с",
        (Seconds, Es) => "En {} segundos",
        (SecondsShort, En) => "{} s",
        (SecondsShort, Ru) => "{} с",
        (SecondsShort, Uk) => "{} с",
        (SecondsShort, Es) => "{} s",
        (History, En) => "Recent screenshots",
        (History, Ru) => "Последние скриншоты",
        (History, Uk) => "Останні знімки",
        (History, Es) => "Capturas recientes",
        (HistoryEmpty, En) => "No screenshots yet",
        (HistoryEmpty, Ru) => "Пока пусто",
        (HistoryEmpty, Uk) => "Поки порожньо",
        (HistoryEmpty, Es) => "Aún no hay capturas",
        (ClearHistory, En) => "Clear history",
        (ClearHistory, Ru) => "Очистить историю",
        (ClearHistory, Uk) => "Очистити історію",
        (ClearHistory, Es) => "Borrar historial",
        (Pin, En) => "Pin to screen",
        (Pin, Ru) => "Закрепить поверх окон",
        (Pin, Uk) => "Закріпити поверх вікон",
        (Pin, Es) => "Fijar en pantalla",
        (Scroll, En) => "Scrolling screenshot",
        (Scroll, Ru) => "Скриншот с прокруткой",
        (Scroll, Uk) => "Знімок із прокручуванням",
        (Scroll, Es) => "Captura con desplazamiento",
        (ScrollHint, En) => "Scroll down. Enter or click: done",
        (ScrollHint, Ru) => "Прокручивайте вниз. Enter или клик: готово",
        (ScrollHint, Uk) => "Прокручуйте вниз. Enter або клік: готово",
        (ScrollHint, Es) => "Desplázate hacia abajo. Enter o clic: listo",
        (ScrollHeight, En) => "{} px so far, Esc cancels",
        (ScrollHeight, Ru) => "Уже {} px, Esc отменяет",
        (ScrollHeight, Uk) => "Уже {} px, Esc скасовує",
        (ScrollHeight, Es) => "{} px hasta ahora, Esc cancela",
        (ScrollPage, En) => "Scrolling screenshot of a page",
        (ScrollPage, Ru) => "Скриншот страницы с прокруткой",
        (ScrollPage, Uk) => "Знімок сторінки з прокручуванням",
        (ScrollPage, Es) => "Captura de página larga",
        (ScrollPageHint, En) => "Click a window or select the page: Snapt will scroll it",
        (ScrollPageHint, Ru) => "Кликните по окну или выделите страницу: Snapt прокрутит её сам",
        (ScrollPageHint, Uk) => "Клацніть вікно або виділіть сторінку: Snapt прокрутить її сам",
        (ScrollPageHint, Es) => {
            "Haz clic en una ventana o selecciona la página: Snapt la desplazará"
        }
        (ScrollSelectFirst, En) => "Select the page first, or click a window",
        (ScrollSelectFirst, Ru) => "Сначала выделите страницу или кликните по окну",
        (ScrollSelectFirst, Uk) => "Спочатку виділіть сторінку або клацніть вікно",
        (ScrollSelectFirst, Es) => "Selecciona la página primero o haz clic en una ventana",
        (ScrollTop, En) => "Going to the top of the page…",
        (ScrollTop, Ru) => "Перехожу в начало страницы…",
        (ScrollTop, Uk) => "Переходжу на початок сторінки…",
        (ScrollTop, Es) => "Subiendo al principio de la página…",
        (ScrollAuto, En) => "Scrolling the page. Enter or click: done",
        (ScrollAuto, Ru) => "Листаю страницу. Enter или клик: готово",
        (ScrollAuto, Uk) => "Гортаю сторінку. Enter або клік: готово",
        (ScrollAuto, Es) => "Desplazando la página. Enter o clic: listo",
        (ScrollAutoHeight, En) => "{} px, move the mouse to scroll by hand",
        (ScrollAutoHeight, Ru) => "{} px, двиньте мышь, чтобы листать самому",
        (ScrollAutoHeight, Uk) => "{} px, рухніть мишею, щоб гортати самому",
        (ScrollAutoHeight, Es) => "{} px, mueve el ratón para desplazarte a mano",
        (ScrollLost, En) => "Too fast: scroll back up a little",
        (ScrollLost, Ru) => "Слишком быстро: верните чуть выше",
        (ScrollLost, Uk) => "Занадто швидко: поверніть трохи вище",
        (ScrollLost, Es) => "Demasiado rápido: vuelve a subir un poco",
        (ScrollByHand, En) => "Can't scroll it myself: scroll down by hand",
        (ScrollByHand, Ru) => "Сам не листается: листайте вниз вручную",
        (ScrollByHand, Uk) => "Сама не гортається: гортайте вниз вручну",
        (ScrollByHand, Es) => "No se puede desplazar solo: baja a mano",
        (Record, En) => "Record video",
        (Record, Ru) => "Записать видео",
        (Record, Uk) => "Записати відео",
        (Record, Es) => "Grabar video",
        (RecordHint, En) => "Recording. Enter or click: stop",
        (RecordHint, Ru) => "Идёт запись. Enter или клик: стоп",
        (RecordHint, Uk) => "Іде запис. Enter або клік: стоп",
        (RecordHint, Es) => "Grabando. Enter o clic: parar",
        (RecordTime, En) => "{}, Esc cancels",
        (RecordTime, Ru) => "{}, Esc отменяет",
        (RecordTime, Uk) => "{}, Esc скасовує",
        (RecordTime, Es) => "{}, Esc cancela",
        (RecordTitle, En) => "Save recording",
        (RecordTitle, Ru) => "Сохранить запись",
        (RecordTitle, Uk) => "Зберегти запис",
        (RecordTitle, Es) => "Guardar grabación",
        (GifVideo, En) => "GIF animation",
        (GifVideo, Ru) => "GIF-анимация",
        (GifVideo, Uk) => "GIF-анімація",
        (GifVideo, Es) => "Animación GIF",
        (Mp4Video, En) => "MP4 video",
        (Mp4Video, Ru) => "Видео MP4",
        (Mp4Video, Uk) => "Відео MP4",
        (Mp4Video, Es) => "Video MP4",
        (ReadQr, En) => "Read QR code",
        (ReadQr, Ru) => "Прочитать QR-код",
        (ReadQr, Uk) => "Прочитати QR-код",
        (ReadQr, Es) => "Leer código QR",
        (NoQr, En) => "No QR code found in the selection.",
        (NoQr, Ru) => "В выделенной области нет QR-кода.",
        (NoQr, Uk) => "У виділеній області немає QR-коду.",
        (NoQr, Es) => "No se encontró ningún código QR en la selección.",
        (HidePersonal, En) => "Hide personal data",
        (HidePersonal, Ru) => "Скрыть личные данные",
        (HidePersonal, Uk) => "Приховати особисті дані",
        (HidePersonal, Es) => "Ocultar datos personales",
        (Redacting, En) => "Looking for e-mails, phones and card numbers…",
        (Redacting, Ru) => "Ищем почты, телефоны и номера карт…",
        (Redacting, Uk) => "Шукаємо пошти, телефони й номери карток…",
        (Redacting, Es) => "Buscando correos, teléfonos y números de tarjeta…",
        (NothingToHide, En) => "No e-mails, phones or card numbers found.",
        (NothingToHide, Ru) => "Почт, телефонов и номеров карт не найдено.",
        (NothingToHide, Uk) => "Пошт, телефонів і номерів карток не знайдено.",
        (NothingToHide, Es) => "No se encontraron correos, teléfonos ni números de tarjeta.",
        (SettingsFile, En) => "Settings file",
        (SettingsFile, Ru) => "Файл настроек",
        (SettingsFile, Uk) => "Файл налаштувань",
        (SettingsFile, Es) => "Archivo de configuración",
        (HintSettingsFile, En) => {
            "Save all settings to a file to keep a copy or move them to another computer."
        }
        (HintSettingsFile, Ru) => {
            "Сохраните все настройки в файл, чтобы сделать копию или перенести их на другой компьютер."
        }
        (HintSettingsFile, Uk) => {
            "Збережіть усі налаштування у файл, щоб мати копію або перенести їх на інший комп’ютер."
        }
        (HintSettingsFile, Es) => {
            "Guarda toda la configuración en un archivo para tener una copia o pasarla a otro equipo."
        }
        (Export, En) => "Export…",
        (Export, Ru) => "Экспорт…",
        (Export, Uk) => "Експорт…",
        (Export, Es) => "Exportar…",
        (Import, En) => "Import…",
        (Import, Ru) => "Импорт…",
        (Import, Uk) => "Імпорт…",
        (Import, Es) => "Importar…",
        (ImportFailed, En) => "That file holds no Snapt settings; nothing changed.",
        (ImportFailed, Ru) => "В этом файле нет настроек Snapt, ничего не изменилось.",
        (ImportFailed, Uk) => "У цьому файлі немає налаштувань Snapt, нічого не змінилося.",
        (ImportFailed, Es) => "Ese archivo no contiene configuración de Snapt; no se cambió nada.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_codes_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_code("uk_UA.UTF-8"), Some(Lang::Uk));
        assert_eq!(Lang::from_code("es-ES"), Some(Lang::Es));
        assert_eq!(Lang::from_code("es_419"), Some(Lang::Es));
        assert_eq!(Lang::from_code("de-DE"), None);
    }

    #[test]
    fn the_bundled_font_covers_every_translation() {
        // The bundled fonts hold Latin and Cyrillic; a glyph outside it would draw as a box.
        for lang in Lang::ALL {
            for c in lang.name().chars() {
                assert!(crate::font::has_glyph(c), "{c:?} in {lang:?}");
            }
            for key in [
                T::Search,
                T::SearchFallback,
                T::OcrMissingWindows,
                T::StartAtLogin,
                T::ShortcutInvalid,
                T::ReplaceQuestion,
                T::HintWindowOpensEditor,
                T::HintFileName,
                T::ReadQr,
                T::NoQr,
                T::HidePersonal,
                T::Redacting,
                T::NothingToHide,
                T::HintSettingsFile,
                T::ImportFailed,
            ] {
                for c in tr(lang, key).chars() {
                    assert!(crate::font::has_glyph(c), "{c:?} in {key:?} ({lang:?})");
                }
            }
        }
    }
}
