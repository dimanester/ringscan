//! All user-visible text, in Ukrainian, English, Spanish, German, French and
//! Chinese (Simplified).
//!
//! Every string lives in one [`Strings`] table per language. A struct (not a
//! key → string map) makes a missing translation a compile error, so the
//! localized UI can never leak an English string. Text with numbers goes
//! through the small helper methods on [`Tr`], which pick the right plural
//! form (Ukrainian has three: 1 файл, 2 файли, 5 файлів; English, Spanish,
//! German and French have one and other; Chinese has one form) and number
//! formatting from `ringscan_core::format`.
//!
//! Counts are grouped with a no-break space (U+00A0) in Ukrainian and
//! French, with a dot in Spanish and German and with a comma in Chinese
//! and English. U+00A0 is used rather than the narrow no-break space (U+202F):
//! in Segoe UI Variable the narrow space is 1.7 px wide at 12.5 px, no wider
//! than the side bearings of a "1" or "7", so `1 137 193` read as `1137193`.
//!
//! The UI reads the active table through [`Tr`], a `Copy` handle created
//! once per frame from the language setting.

use ringscan_core::{Lang, format};

/// The text of one language.
pub struct Strings {
    pub app_name: &'static str,
    pub this_pc: &'static str,
    pub drives: &'static str,
    pub local_disk: &'static str,
    pub choose_folder: &'static str,
    pub choose_folder_tip: &'static str,
    pub recycle_bin: &'static str,
    pub empty_bin: &'static str,
    pub installed_apps: &'static str,
    pub installed_apps_tip: &'static str,
    pub unknown: &'static str,
    pub scan_drive_tip: &'static str,

    pub back_tip: &'static str,
    pub up_tip: &'static str,
    pub rescan_tip: &'static str,
    pub cancel_scan_tip: &'static str,
    pub search_hint: &'static str,
    pub search_tip: &'static str,
    pub clear_search_tip: &'static str,
    pub on_disk: &'static str,
    pub logical: &'static str,
    pub size_mode_tip: &'static str,
    pub colors_folders: &'static str,
    pub colors_types: &'static str,
    pub colors_age: &'static str,
    pub color_mode_tip: &'static str,
    pub settings: &'static str,
    pub language: &'static str,
    pub lang_auto: &'static str,
    pub theme: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub show_free: &'static str,
    pub max_depth: &'static str,
    pub rings_auto: &'static str,
    pub rings_auto_tip: &'static str,
    pub rings_fixed_tip: &'static str,
    pub min_arc: &'static str,
    pub explorer_menu: &'static str,
    pub explorer_menu_tip: &'static str,
    pub run_as_admin: &'static str,
    pub run_as_admin_tip: &'static str,
    pub panel_toggle_tip: &'static str,
    pub scan_parent_tip: &'static str,

    pub support: &'static str,
    pub support_menu: &'static str,
    pub support_title: &'static str,
    pub support_text: &'static str,
    pub support_jar: &'static str,
    pub support_jar_sub: &'static str,
    pub support_usdt_warn: &'static str,
    pub support_btc_warn: &'static str,
    pub support_copy: &'static str,
    pub support_copied: &'static str,
    pub support_all: &'static str,
    pub close: &'static str,

    pub free_space: &'static str,
    pub unaccounted: &'static str,
    pub unaccounted_note: &'static str,
    pub reserved: &'static str,
    pub reserved_note: &'static str,
    pub orphaned: &'static str,
    pub reparse_note: &'static str,
    pub error_note: &'static str,
    pub cloud_note: &'static str,
    pub of_parent: &'static str,
    pub of_focus: &'static str,
    pub modified: &'static str,
    pub click_up_tip: &'static str,
    pub empty: &'static str,
    pub nothing_scanned: &'static str,

    pub menu_zoom: &'static str,
    pub menu_open: &'static str,
    pub menu_reveal: &'static str,
    pub menu_copy_path: &'static str,
    pub menu_rescan: &'static str,
    pub menu_recycle: &'static str,
    pub menu_delete: &'static str,
    pub menu_properties: &'static str,

    pub tab_contents: &'static str,
    pub tab_largest: &'static str,
    pub tab_types: &'static str,
    pub col_name: &'static str,
    pub col_size: &'static str,
    pub col_percent: &'static str,
    pub col_files: &'static str,
    pub col_modified: &'static str,
    pub no_files: &'static str,
    pub computing: &'static str,
    pub no_ext: &'static str,
    pub nothing_found: &'static str,
    pub search_results: &'static str,

    pub st_scanning: &'static str,
    pub st_done: &'static str,
    pub st_cancelled: &'static str,
    pub st_idle: &'static str,
    pub bg_stop_tip: &'static str,
    pub method_walk: &'static str,
    pub method_demo: &'static str,
    pub method_mft: &'static str,
    pub method_mixed: &'static str,
    pub method_pending: &'static str,
    pub method_tip_admin: &'static str,
    pub note_not_elevated: &'static str,
    pub note_no_drive_info: &'static str,
    pub note_folder_only: &'static str,
    pub focus: &'static str,

    pub dlg_recycle_title: &'static str,
    pub dlg_delete_title: &'static str,
    pub dlg_delete_warning: &'static str,
    pub dlg_empty_title: &'static str,
    pub dlg_empty_text: &'static str,
    pub cancel: &'static str,
    pub btn_recycle: &'static str,
    pub btn_delete: &'static str,
    pub btn_empty: &'static str,
    pub total: &'static str,

    pub toast_copied: &'static str,
    pub toast_not_recyclable: &'static str,
    pub toast_script_skipped: &'static str,
    pub toast_error: &'static str,
    pub toast_not_found: &'static str,
    pub toast_recycled: &'static str,
    pub toast_deleted: &'static str,
    pub toast_busy: &'static str,
    pub toast_item_changed: &'static str,
    pub toast_open_link_failed: &'static str,

    pub grp_video: &'static str,
    pub grp_audio: &'static str,
    pub grp_images: &'static str,
    pub grp_archives: &'static str,
    pub grp_programs: &'static str,
    pub grp_documents: &'static str,
    pub grp_code: &'static str,
    pub grp_system: &'static str,
    pub grp_other: &'static str,

    pub age_day: &'static str,
    pub age_week: &'static str,
    pub age_month: &'static str,
    pub age_year: &'static str,
    pub age_3y: &'static str,
    pub age_10y: &'static str,
    /// Legend row for the hatched wedges above unaccounted / reserved space.
    pub legend_unaccounted: &'static str,

    pub month_short: [&'static str; 12],
}

pub static UK: Strings = Strings {
    app_name: "RingScan",
    this_pc: "Цей ПК",
    drives: "Диски",
    local_disk: "Локальний диск",
    choose_folder: "Вибрати папку…",
    choose_folder_tip: "Сканувати будь-яку папку",
    recycle_bin: "Кошик",
    empty_bin: "Очистити…",
    installed_apps: "Встановлені програми",
    installed_apps_tip: "Відкрити «Параметри › Програми › Встановлені програми»",
    unknown: "невідомо",
    scan_drive_tip: "Сканувати диск",

    back_tip: "Назад (Alt+←, Backspace)",
    up_tip: "На рівень вище (Alt+↑)",
    rescan_tip: "Пересканувати поточну папку (F5)",
    cancel_scan_tip: "Зупинити сканування",
    search_hint: "Пошук",
    search_tip: "Пошук за назвою в поточній папці (Ctrl+F)",
    clear_search_tip: "Очистити пошук (Esc)",
    on_disk: "На диску",
    logical: "Логічний",
    size_mode_tip: "Розмір на диску (з урахуванням стиснення) або логічний розмір файлів",
    colors_folders: "Папки",
    colors_types: "Типи",
    colors_age: "Вік",
    color_mode_tip: "Розфарбування діаграми",
    settings: "Налаштування",
    language: "Мова",
    lang_auto: "Як у системі",
    theme: "Тема",
    theme_system: "Як у системі",
    theme_light: "Світла",
    theme_dark: "Темна",
    show_free: "Показувати вільне місце",
    max_depth: "Кільця",
    rings_auto: "Авто",
    rings_auto_tip: "Стільки кілець, скільки вміщається у вікно з місцем для назв",
    rings_fixed_tip: "Вимкніть «Авто», щоб задати кількість",
    min_arc: "Найменша дуга",
    explorer_menu: "Пункт у контекстному меню Провідника",
    explorer_menu_tip: "«Відкрити в RingScan» для папок і дисків (лише для поточного користувача)",
    run_as_admin: "Перезапустити як адміністратор",
    run_as_admin_tip: "Швидке сканування NTFS через MFT потребує прав адміністратора",
    panel_toggle_tip: "Показати або сховати панель",
    scan_parent_tip: "Сканувати цю папку",

    support: "Підтримати",
    support_menu: "Підтримати RingScan…",
    support_title: "Підтримати RingScan",
    support_text: "RingScan безкоштовний і з відкритим кодом. Якщо він вам допоміг, можна підтримати розробку.",
    support_jar: "Банка Monobank",
    support_jar_sub: "Картка, Apple Pay, Google Pay з будь-якої країни",
    support_usdt_warn: "Лише мережа TRON (TRC-20)",
    support_btc_warn: "Лише мережа Bitcoin",
    support_copy: "Копіювати адресу",
    support_copied: "Адресу скопійовано",
    support_all: "Усі способи на GitHub",
    close: "Закрити",

    free_space: "Вільне місце",
    unaccounted: "Неврахований простір",
    unaccounted_note: "Зайняте місце, яке не вдалося просканувати (системні або недоступні дані)",
    reserved: "Резерв Windows",
    reserved_note: "Місце, яке Windows тримає про запас (для оновлень і потреб NTFS); файлів у ньому немає",
    orphaned: "Файли без папки",
    reparse_note: "Точка з'єднання або символьне посилання — вміст не враховано",
    error_note: "Не вдалося прочитати повністю",
    cloud_note: "Хмарний файл (враховано лише локальну частину)",
    of_parent: "від батьківської",
    of_focus: "від поточної",
    modified: "Змінено",
    click_up_tip: "Клацніть, щоб піднятися на рівень вище",
    empty: "Порожньо",
    nothing_scanned: "Виберіть диск або папку ліворуч",

    menu_zoom: "Наблизити",
    menu_open: "Відкрити",
    menu_reveal: "Показати в Провіднику",
    menu_copy_path: "Копіювати шлях",
    menu_rescan: "Пересканувати",
    menu_recycle: "Перемістити в кошик…",
    menu_delete: "Видалити назавжди…",
    menu_properties: "Властивості",

    tab_contents: "Вміст",
    tab_largest: "Найбільші файли",
    tab_types: "Типи файлів",
    col_name: "Назва",
    col_size: "Розмір",
    col_percent: "Частка",
    col_files: "Файлів",
    col_modified: "Змінено",
    no_files: "Тут немає файлів",
    computing: "Обчислення…",
    no_ext: "(без розширення)",
    nothing_found: "Нічого не знайдено",
    search_results: "Результати пошуку",

    st_scanning: "Сканування",
    st_done: "Готово",
    st_cancelled: "Зупинено",
    st_idle: "Очікування",
    bg_stop_tip: "Зупинити фонові сканування",
    method_walk: "Обхід папок",
    method_demo: "Демонстраційні дані",
    method_mft: "Таблиця MFT",
    method_mixed: "MFT + обхід папок",
    method_pending: "Підготовка",
    method_tip_admin: "Швидке читання MFT потребує прав адміністратора: «Перезапустити як адміністратор» у налаштуваннях",
    note_not_elevated: "без прав адміністратора MFT недоступна, тому диск прочитано обходом папок",
    note_no_drive_info: "не вдалося отримати відомості про диск, тому його прочитано обходом папок",
    note_folder_only: "MFT читається лише для цілого диска, тому папку прочитано обходом",
    focus: "Поточна папка",

    dlg_recycle_title: "Перемістити в кошик?",
    dlg_delete_title: "Видалити назавжди?",
    dlg_delete_warning: "Файли буде видалено без кошика. Цю дію не можна скасувати.",
    dlg_empty_title: "Очистити кошик?",
    dlg_empty_text: "Усі об'єкти в кошику буде видалено назавжди.",
    cancel: "Скасувати",
    btn_recycle: "Перемістити в кошик",
    btn_delete: "Видалити назавжди",
    btn_empty: "Очистити кошик",
    total: "Разом",

    toast_copied: "Шлях скопійовано",
    toast_not_recyclable: "Не можна перемістити в кошик (лише видалити остаточно)",
    toast_script_skipped: "Пропущено в режимі сценарію",
    toast_error: "Помилка",
    toast_not_found: "Шлях не знайдено",
    toast_recycled: "Переміщено в кошик",
    toast_deleted: "Видалено",
    toast_busy: "Дочекайтеся завершення сканування",
    toast_item_changed: "Елемент змінився після вибору (його пересканували), тому нічого не видалено. Спробуйте ще раз",
    toast_open_link_failed: "Не вдалося відкрити посилання",

    grp_video: "Відео",
    grp_audio: "Аудіо",
    grp_images: "Зображення",
    grp_archives: "Архіви та образи",
    grp_programs: "Програми",
    grp_documents: "Документи",
    grp_code: "Код і дані",
    grp_system: "Системні",
    grp_other: "Інше",

    age_day: "сьогодні",
    age_week: "тиждень",
    age_month: "місяць",
    age_year: "рік",
    age_3y: "3 роки",
    age_10y: "10 років",
    legend_unaccounted: "Неврахований / резерв",

    month_short: [
        "січ.",
        "лют.",
        "бер.",
        "квіт.",
        "трав.",
        "черв.",
        "лип.",
        "серп.",
        "вер.",
        "жовт.",
        "лист.",
        "груд.",
    ],
};

pub static ZH: Strings = Strings {
    app_name: "RingScan",
    this_pc: "此电脑",
    drives: "磁盘",
    local_disk: "本地磁盘",
    choose_folder: "选择文件夹…",
    choose_folder_tip: "扫描任意文件夹",
    recycle_bin: "回收站",
    empty_bin: "清空…",
    installed_apps: "已安装的应用",
    installed_apps_tip: "打开“设置 › 应用 › 已安装的应用”",
    unknown: "未知",
    scan_drive_tip: "扫描磁盘",
    back_tip: "后退 (Alt+←, Backspace)",
    up_tip: "上一级 (Alt+↑)",
    rescan_tip: "重新扫描当前文件夹 (F5)",
    cancel_scan_tip: "停止扫描",
    search_hint: "搜索",
    search_tip: "在当前文件夹中按名称搜索 (Ctrl+F)",
    clear_search_tip: "清除搜索 (Esc)",
    on_disk: "占用空间",
    logical: "逻辑大小",
    size_mode_tip: "磁盘占用空间（考虑压缩）或文件逻辑大小",
    colors_folders: "文件夹",
    colors_types: "文件类型",
    colors_age: "时间",
    color_mode_tip: "图表配色",
    settings: "设置",
    language: "语言",
    lang_auto: "跟随系统",
    theme: "主题",
    theme_system: "跟随系统",
    theme_light: "浅色",
    theme_dark: "深色",
    show_free: "显示可用空间",
    max_depth: "环数",
    rings_auto: "自动",
    rings_auto_tip: "在窗口内尽量多显示几环，并为名称留出空间",
    rings_fixed_tip: "关闭“自动”即可指定环数",
    min_arc: "最小弧度",
    explorer_menu: "资源管理器右键菜单项",
    explorer_menu_tip: "为文件夹和磁盘添加“在 RingScan 中打开”（仅当前用户）",
    run_as_admin: "以管理员身份重新启动",
    run_as_admin_tip: "快速 NTFS 扫描会读取 MFT，需要管理员权限",
    panel_toggle_tip: "显示或隐藏面板",
    scan_parent_tip: "扫描此文件夹",
    support: "支持",
    support_menu: "支持 RingScan…",
    support_title: "支持 RingScan",
    support_text: "RingScan 是免费的开源软件。如果它帮到了您，可以支持它的开发。",
    support_jar: "Monobank 募捐罐",
    support_jar_sub: "支持银行卡、Apple Pay、Google Pay，任何国家/地区均可",
    support_usdt_warn: "仅限 TRON (TRC-20) 网络",
    support_btc_warn: "仅限 Bitcoin 网络",
    support_copy: "复制地址",
    support_copied: "地址已复制",
    support_all: "在 GitHub 上查看所有方式",
    close: "关闭",
    free_space: "可用空间",
    unaccounted: "未统计空间",
    unaccounted_note: "扫描无法看到的已用空间（系统或不可访问的数据）",
    reserved: "Windows 保留空间",
    reserved_note: "Windows 保留的空间（用于更新和 NTFS）；其中没有文件",
    orphaned: "孤立文件",
    reparse_note: "目录联接或符号链接：不计入内容",
    error_note: "无法完整读取",
    cloud_note: "云端文件（仅计入本地部分）",
    of_parent: "占父级",
    of_focus: "占当前",
    modified: "修改时间",
    click_up_tip: "单击返回上一级",
    empty: "空",
    nothing_scanned: "请在左侧选择磁盘或文件夹",
    menu_zoom: "放大",
    menu_open: "打开",
    menu_reveal: "在资源管理器中显示",
    menu_copy_path: "复制路径",
    menu_rescan: "重新扫描",
    menu_recycle: "移到回收站…",
    menu_delete: "永久删除…",
    menu_properties: "属性",
    tab_contents: "内容",
    tab_largest: "最大的文件",
    tab_types: "文件类型",
    col_name: "名称",
    col_size: "大小",
    col_percent: "占比",
    col_files: "文件数",
    col_modified: "修改时间",
    no_files: "这里没有文件",
    computing: "正在计算…",
    no_ext: "（无扩展名）",
    nothing_found: "未找到任何内容",
    search_results: "搜索结果",
    st_scanning: "正在扫描",
    st_done: "完成",
    st_cancelled: "已停止",
    st_idle: "空闲",
    bg_stop_tip: "停止后台扫描",
    method_walk: "遍历文件夹",
    method_demo: "演示数据",
    method_mft: "MFT",
    method_mixed: "MFT + 遍历文件夹",
    method_pending: "准备中",
    method_tip_admin: "读取 MFT（快速）需要管理员权限：请在设置中选择“以管理员身份重新启动”",
    note_not_elevated: "未以管理员身份运行：无法读取 MFT，因此改为遍历文件夹扫描磁盘",
    note_no_drive_info: "无法读取磁盘信息，因此改为遍历文件夹扫描磁盘",
    note_folder_only: "MFT 仅适用于整个磁盘，因此改为遍历文件夹扫描该文件夹",
    focus: "当前文件夹",
    dlg_recycle_title: "移到回收站？",
    dlg_delete_title: "永久删除？",
    dlg_delete_warning: "文件将绕过回收站直接删除，此操作无法撤销。",
    dlg_empty_title: "清空回收站？",
    dlg_empty_text: "回收站中的所有项目都将被永久删除。",
    cancel: "取消",
    btn_recycle: "移到回收站",
    btn_delete: "永久删除",
    btn_empty: "清空回收站",
    total: "总计",
    toast_copied: "路径已复制",
    toast_not_recyclable: "无法移到回收站（只能永久删除）",
    toast_script_skipped: "脚本模式下已跳过",
    toast_error: "错误",
    toast_not_found: "找不到路径",
    toast_recycled: "已移到回收站",
    toast_deleted: "已删除",
    toast_busy: "请等待扫描结束",
    toast_item_changed: "所选项目在选中后发生了变化（已重新扫描），因此未删除。请重试",
    toast_open_link_failed: "无法打开链接",
    grp_video: "视频",
    grp_audio: "音频",
    grp_images: "图片",
    grp_archives: "压缩包与映像",
    grp_programs: "程序",
    grp_documents: "文档",
    grp_code: "代码与数据",
    grp_system: "系统",
    grp_other: "其他",
    age_day: "今天",
    age_week: "一周",
    age_month: "一个月",
    age_year: "一年",
    age_3y: "3 年",
    age_10y: "10 年",
    legend_unaccounted: "未统计 / 保留",
    month_short: [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],
};

pub static ES: Strings = Strings {
    app_name: "RingScan",
    this_pc: "Este equipo",
    drives: "Unidades",
    local_disk: "Disco local",
    choose_folder: "Elegir carpeta…",
    choose_folder_tip: "Analizar cualquier carpeta",
    recycle_bin: "Papelera",
    empty_bin: "Vaciar…",
    installed_apps: "Aplicaciones instaladas",
    installed_apps_tip: "Abrir Configuración › Aplicaciones › Aplicaciones instaladas",
    unknown: "desconocido",
    scan_drive_tip: "Analizar unidad",
    back_tip: "Atrás (Alt+←, Retroceso)",
    up_tip: "Subir un nivel (Alt+↑)",
    rescan_tip: "Volver a analizar la carpeta actual (F5)",
    cancel_scan_tip: "Detener el análisis",
    search_hint: "Buscar",
    search_tip: "Buscar por nombre en la carpeta actual (Ctrl+F)",
    clear_search_tip: "Borrar búsqueda (Esc)",
    on_disk: "En disco",
    logical: "Lógico",
    size_mode_tip: "Tamaño en disco (con compresión) o tamaño lógico de los archivos",
    colors_folders: "Carpetas",
    colors_types: "Tipos",
    colors_age: "Antigüedad",
    color_mode_tip: "Colores del gráfico",
    settings: "Configuración",
    language: "Idioma",
    lang_auto: "Predeterminado del sistema",
    theme: "Tema",
    theme_system: "Predeterminado del sistema",
    theme_light: "Claro",
    theme_dark: "Oscuro",
    show_free: "Mostrar espacio libre",
    max_depth: "Anillos",
    rings_auto: "Automático",
    rings_auto_tip: "Tantos anillos como quepan en la ventana con espacio para los nombres",
    rings_fixed_tip: "Desactiva Automático para elegir un número",
    min_arc: "Arco mínimo",
    explorer_menu: "Entrada en el menú contextual del Explorador",
    explorer_menu_tip: "“Abrir en RingScan” para carpetas y unidades (solo el usuario actual)",
    run_as_admin: "Reiniciar como administrador",
    run_as_admin_tip: "El análisis rápido de NTFS lee la MFT y requiere permisos de administrador",
    panel_toggle_tip: "Mostrar u ocultar el panel",
    scan_parent_tip: "Analizar esta carpeta",
    support: "Apoyar",
    support_menu: "Apoyar RingScan…",
    support_title: "Apoya RingScan",
    support_text: "RingScan es gratuito y de código abierto. Si te ha ayudado, puedes apoyar su desarrollo.",
    support_jar: "Hucha de Monobank",
    support_jar_sub: "Tarjeta, Apple Pay, Google Pay, desde cualquier país",
    support_usdt_warn: "Solo la red TRON (TRC-20)",
    support_btc_warn: "Solo la red Bitcoin",
    support_copy: "Copiar dirección",
    support_copied: "Dirección copiada",
    support_all: "Todas las opciones en GitHub",
    close: "Cerrar",
    free_space: "Espacio libre",
    unaccounted: "Sin contabilizar",
    unaccounted_note: "Espacio usado que el análisis no pudo ver (datos del sistema o inaccesibles)",
    reserved: "Reservado por Windows",
    reserved_note: "Espacio que Windows mantiene en reserva (para actualizaciones y NTFS); no contiene archivos",
    orphaned: "Archivos huérfanos",
    reparse_note: "Punto de unión o vínculo simbólico: contenido no contabilizado",
    error_note: "No se pudo leer por completo",
    cloud_note: "Archivo en la nube (solo se cuenta la parte local)",
    of_parent: "del superior",
    of_focus: "del actual",
    modified: "Modificado",
    click_up_tip: "Haz clic para subir un nivel",
    empty: "Vacío",
    nothing_scanned: "Elige una unidad o una carpeta a la izquierda",
    menu_zoom: "Acercar",
    menu_open: "Abrir",
    menu_reveal: "Mostrar en el Explorador",
    menu_copy_path: "Copiar ruta",
    menu_rescan: "Volver a analizar",
    menu_recycle: "Mover a la Papelera de reciclaje…",
    menu_delete: "Eliminar permanentemente…",
    menu_properties: "Propiedades",
    tab_contents: "Contenido",
    tab_largest: "Más grandes",
    tab_types: "Tipos",
    col_name: "Nombre",
    col_size: "Tamaño",
    col_percent: "Proporción",
    col_files: "Archivos",
    col_modified: "Modificado",
    no_files: "Aquí no hay archivos",
    computing: "Calculando…",
    no_ext: "(sin extensión)",
    nothing_found: "No se encontró nada",
    search_results: "Resultados de búsqueda",
    st_scanning: "Analizando",
    st_done: "Listo",
    st_cancelled: "Detenido",
    st_idle: "Inactivo",
    bg_stop_tip: "Detener los análisis en segundo plano",
    method_walk: "Recorrido de carpetas",
    method_demo: "Datos de demostración",
    method_mft: "MFT",
    method_mixed: "MFT + recorrido de carpetas",
    method_pending: "Preparando",
    method_tip_admin: "Leer la MFT (rápido) requiere permisos de administrador: “Reiniciar como administrador” en la configuración",
    note_not_elevated: "sin elevación: no se puede leer la MFT, así que se recorrió la unidad",
    note_no_drive_info: "no se pudo leer la información de la unidad, así que se recorrió la unidad",
    note_folder_only: "la MFT solo se lee en unidades completas, así que se recorrió la carpeta",
    focus: "Carpeta actual",
    dlg_recycle_title: "¿Mover a la Papelera de reciclaje?",
    dlg_delete_title: "¿Eliminar permanentemente?",
    dlg_delete_warning: "Los archivos omitirán la Papelera de reciclaje. Esta acción no se puede deshacer.",
    dlg_empty_title: "¿Vaciar la Papelera de reciclaje?",
    dlg_empty_text: "Todos los elementos de la Papelera de reciclaje se eliminarán permanentemente.",
    cancel: "Cancelar",
    btn_recycle: "Mover a la Papelera de reciclaje",
    btn_delete: "Eliminar permanentemente",
    btn_empty: "Vaciar la Papelera de reciclaje",
    total: "Total",
    toast_copied: "Ruta copiada",
    toast_not_recyclable: "No se puede mover a la Papelera de reciclaje (solo eliminar permanentemente)",
    toast_script_skipped: "Omitido en modo de script",
    toast_error: "Error",
    toast_not_found: "Ruta no encontrada",
    toast_recycled: "Movido a la Papelera de reciclaje",
    toast_deleted: "Eliminado",
    toast_busy: "Espera a que termine el análisis",
    toast_item_changed: "El elemento cambió después de seleccionarlo (se volvió a analizar), así que no se eliminó nada. Inténtalo de nuevo",
    toast_open_link_failed: "No se pudo abrir el enlace",
    grp_video: "Vídeo",
    grp_audio: "Audio",
    grp_images: "Imágenes",
    grp_archives: "Archivos comprimidos e imágenes",
    grp_programs: "Programas",
    grp_documents: "Documentos",
    grp_code: "Código y datos",
    grp_system: "Sistema",
    grp_other: "Otros",
    age_day: "hoy",
    age_week: "semana",
    age_month: "mes",
    age_year: "año",
    age_3y: "3 años",
    age_10y: "10 años",
    legend_unaccounted: "Sin contabilizar / reservado",
    month_short: [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
    ],
};

pub static DE: Strings = Strings {
    app_name: "RingScan",
    this_pc: "Dieser PC",
    drives: "Laufwerke",
    local_disk: "Lokaler Datenträger",
    choose_folder: "Ordner auswählen…",
    choose_folder_tip: "Beliebigen Ordner scannen",
    recycle_bin: "Papierkorb",
    empty_bin: "Leeren…",
    installed_apps: "Installierte Apps",
    installed_apps_tip: "Einstellungen › Apps › Installierte Apps öffnen",
    unknown: "unbekannt",
    scan_drive_tip: "Laufwerk scannen",
    back_tip: "Zurück (Alt+←, Rücktaste)",
    up_tip: "Eine Ebene höher (Alt+↑)",
    rescan_tip: "Aktuellen Ordner erneut scannen (F5)",
    cancel_scan_tip: "Scan stoppen",
    search_hint: "Suchen",
    search_tip: "Nach Name im aktuellen Ordner suchen (Strg+F)",
    clear_search_tip: "Suche löschen (Esc)",
    on_disk: "Belegt",
    logical: "Logisch",
    size_mode_tip: "Größe auf dem Datenträger (inkl. Komprimierung) oder logische Dateigröße",
    colors_folders: "Ordner",
    colors_types: "Typen",
    colors_age: "Alter",
    color_mode_tip: "Diagrammfarben",
    settings: "Einstellungen",
    language: "Sprache",
    lang_auto: "Systemstandard",
    theme: "Design",
    theme_system: "Systemstandard",
    theme_light: "Hell",
    theme_dark: "Dunkel",
    show_free: "Freien Speicher anzeigen",
    max_depth: "Ringe",
    rings_auto: "Auto",
    rings_auto_tip: "So viele Ringe, wie mit Platz für Namen ins Fenster passen",
    rings_fixed_tip: "„Auto“ ausschalten, um eine Anzahl zu wählen",
    min_arc: "Kleinster Bogen",
    explorer_menu: "Eintrag im Explorer-Kontextmenü",
    explorer_menu_tip: "„In RingScan öffnen“ für Ordner und Laufwerke (nur aktueller Benutzer)",
    run_as_admin: "Als Administrator neu starten",
    run_as_admin_tip: "Der schnelle NTFS-Scan liest die MFT und benötigt Administratorrechte",
    panel_toggle_tip: "Bereich anzeigen oder ausblenden",
    scan_parent_tip: "Diesen Ordner scannen",
    support: "Unterstützen",
    support_menu: "RingScan unterstützen…",
    support_title: "RingScan unterstützen",
    support_text: "RingScan ist kostenlos und quelloffen. Wenn es dir geholfen hat, kannst du die Entwicklung unterstützen.",
    support_jar: "Monobank-Spendenjar",
    support_jar_sub: "Karte, Apple Pay, Google Pay – aus jedem Land",
    support_usdt_warn: "Nur das TRON-Netzwerk (TRC-20)",
    support_btc_warn: "Nur das Bitcoin-Netzwerk",
    support_copy: "Adresse kopieren",
    support_copied: "Adresse kopiert",
    support_all: "Alle Möglichkeiten auf GitHub",
    close: "Schließen",
    free_space: "Freier Speicher",
    unaccounted: "Nicht erfasst",
    unaccounted_note: "Belegter Speicher, den der Scan nicht sehen konnte (System- oder unzugängliche Daten)",
    reserved: "Von Windows reserviert",
    reserved_note: "Speicher, den Windows in Reserve hält (für Updates und NTFS); darin liegen keine Dateien",
    orphaned: "Verwaiste Dateien",
    reparse_note: "Junction oder symbolischer Link: Inhalt nicht gezählt",
    error_note: "Konnte nicht vollständig gelesen werden",
    cloud_note: "Cloud-Datei (nur der lokale Teil wird gezählt)",
    of_parent: "vom übergeordneten",
    of_focus: "vom aktuellen",
    modified: "Geändert",
    click_up_tip: "Klicken, um eine Ebene höher zu gehen",
    empty: "Leer",
    nothing_scanned: "Links ein Laufwerk oder einen Ordner auswählen",
    menu_zoom: "Vergrößern",
    menu_open: "Öffnen",
    menu_reveal: "Im Explorer anzeigen",
    menu_copy_path: "Pfad kopieren",
    menu_rescan: "Erneut scannen",
    menu_recycle: "In den Papierkorb verschieben…",
    menu_delete: "Endgültig löschen…",
    menu_properties: "Eigenschaften",
    tab_contents: "Inhalt",
    tab_largest: "Größte Dateien",
    tab_types: "Dateitypen",
    col_name: "Name",
    col_size: "Größe",
    col_percent: "Anteil",
    col_files: "Dateien",
    col_modified: "Geändert",
    no_files: "Hier sind keine Dateien",
    computing: "Wird berechnet…",
    no_ext: "(ohne Endung)",
    nothing_found: "Nichts gefunden",
    search_results: "Suchergebnisse",
    st_scanning: "Scannen",
    st_done: "Fertig",
    st_cancelled: "Gestoppt",
    st_idle: "Bereit",
    bg_stop_tip: "Hintergrund-Scans stoppen",
    method_walk: "Ordnerdurchlauf",
    method_demo: "Demodaten",
    method_mft: "MFT",
    method_mixed: "MFT + Ordnerdurchlauf",
    method_pending: "Wird vorbereitet",
    method_tip_admin: "Das schnelle Lesen der MFT benötigt Administratorrechte: „Als Administrator neu starten“ in den Einstellungen",
    note_not_elevated: "nicht als Administrator: Die MFT kann nicht gelesen werden, daher wurde das Laufwerk per Ordnerdurchlauf gelesen",
    note_no_drive_info: "die Laufwerksinformationen konnten nicht gelesen werden, daher wurde das Laufwerk per Ordnerdurchlauf gelesen",
    note_folder_only: "die MFT wird nur für ganze Laufwerke gelesen, daher wurde der Ordner per Ordnerdurchlauf gelesen",
    focus: "Aktueller Ordner",
    dlg_recycle_title: "In den Papierkorb verschieben?",
    dlg_delete_title: "Endgültig löschen?",
    dlg_delete_warning: "Die Dateien umgehen den Papierkorb. Das lässt sich nicht rückgängig machen.",
    dlg_empty_title: "Papierkorb leeren?",
    dlg_empty_text: "Alle Elemente im Papierkorb werden endgültig gelöscht.",
    cancel: "Abbrechen",
    btn_recycle: "In den Papierkorb verschieben",
    btn_delete: "Endgültig löschen",
    btn_empty: "Papierkorb leeren",
    total: "Gesamt",
    toast_copied: "Pfad kopiert",
    toast_not_recyclable: "Kann nicht in den Papierkorb verschoben werden (nur endgültig löschen)",
    toast_script_skipped: "Im Skriptmodus übersprungen",
    toast_error: "Fehler",
    toast_not_found: "Pfad nicht gefunden",
    toast_recycled: "In den Papierkorb verschoben",
    toast_deleted: "Gelöscht",
    toast_busy: "Warten, bis der Scan abgeschlossen ist",
    toast_item_changed: "Das Element hat sich nach der Auswahl geändert (es wurde erneut gescannt), daher wurde nichts gelöscht. Bitte erneut versuchen",
    toast_open_link_failed: "Link konnte nicht geöffnet werden",
    grp_video: "Video",
    grp_audio: "Audio",
    grp_images: "Bilder",
    grp_archives: "Archive und Images",
    grp_programs: "Programme",
    grp_documents: "Dokumente",
    grp_code: "Code und Daten",
    grp_system: "System",
    grp_other: "Sonstiges",
    age_day: "heute",
    age_week: "Woche",
    age_month: "Monat",
    age_year: "Jahr",
    age_3y: "3 Jahre",
    age_10y: "10 Jahre",
    legend_unaccounted: "Nicht erfasst / reserviert",
    month_short: [
        "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.",
        "Dez.",
    ],
};

pub static FR: Strings = Strings {
    app_name: "RingScan",
    this_pc: "Ce PC",
    drives: "Lecteurs",
    local_disk: "Disque local",
    choose_folder: "Choisir un dossier…",
    choose_folder_tip: "Analyser n’importe quel dossier",
    recycle_bin: "Corbeille",
    empty_bin: "Vider…",
    installed_apps: "Applications installées",
    installed_apps_tip: "Ouvrir Paramètres › Applications › Applications installées",
    unknown: "inconnu",
    scan_drive_tip: "Analyser le lecteur",
    back_tip: "Retour (Alt+←, Retour arrière)",
    up_tip: "Monter d’un niveau (Alt+↑)",
    rescan_tip: "Réanalyser le dossier actuel (F5)",
    cancel_scan_tip: "Arrêter l’analyse",
    search_hint: "Rechercher",
    search_tip: "Rechercher par nom dans le dossier actuel (Ctrl+F)",
    clear_search_tip: "Effacer la recherche (Échap)",
    on_disk: "Sur disque",
    logical: "Logique",
    size_mode_tip: "Taille sur le disque (compression comprise) ou taille logique des fichiers",
    colors_folders: "Dossiers",
    colors_types: "Types",
    colors_age: "Âge",
    color_mode_tip: "Couleurs du graphique",
    settings: "Paramètres",
    language: "Langue",
    lang_auto: "Comme dans le système",
    theme: "Thème",
    theme_system: "Comme dans le système",
    theme_light: "Clair",
    theme_dark: "Sombre",
    show_free: "Afficher l’espace libre",
    max_depth: "Anneaux",
    rings_auto: "Auto",
    rings_auto_tip: "Autant d’anneaux que possible dans la fenêtre, avec la place pour les noms",
    rings_fixed_tip: "Désactivez « Auto » pour choisir un nombre",
    min_arc: "Plus petit arc",
    explorer_menu: "Entrée du menu contextuel de l’Explorateur",
    explorer_menu_tip: "« Ouvrir dans RingScan » pour les dossiers et les lecteurs (utilisateur actuel uniquement)",
    run_as_admin: "Redémarrer en tant qu’administrateur",
    run_as_admin_tip: "L’analyse NTFS rapide lit la MFT et nécessite des droits d’administrateur",
    panel_toggle_tip: "Afficher ou masquer le panneau",
    scan_parent_tip: "Analyser ce dossier",
    support: "Soutenir",
    support_menu: "Soutenir RingScan…",
    support_title: "Soutenir RingScan",
    support_text: "RingScan est gratuit et open source. S’il vous a aidé, vous pouvez soutenir son développement.",
    support_jar: "Cagnotte Monobank",
    support_jar_sub: "Carte, Apple Pay, Google Pay – depuis n’importe quel pays",
    support_usdt_warn: "Réseau TRON (TRC-20) uniquement",
    support_btc_warn: "Réseau Bitcoin uniquement",
    support_copy: "Copier l’adresse",
    support_copied: "Adresse copiée",
    support_all: "Toutes les options sur GitHub",
    close: "Fermer",
    free_space: "Espace libre",
    unaccounted: "Non comptabilisé",
    unaccounted_note: "Espace utilisé que l’analyse n’a pas pu voir (données système ou inaccessibles)",
    reserved: "Réservé par Windows",
    reserved_note: "Espace que Windows garde en réserve (pour les mises à jour et NTFS) ; il ne contient aucun fichier",
    orphaned: "Fichiers orphelins",
    reparse_note: "Point de jonction ou lien symbolique : contenu non compté",
    error_note: "Impossible de tout lire",
    cloud_note: "Fichier cloud (seule la partie locale est comptée)",
    of_parent: "du parent",
    of_focus: "de l’actuel",
    modified: "Modifié",
    click_up_tip: "Cliquez pour remonter d’un niveau",
    empty: "Vide",
    nothing_scanned: "Choisissez un lecteur ou un dossier à gauche",
    menu_zoom: "Zoomer",
    menu_open: "Ouvrir",
    menu_reveal: "Afficher dans l’Explorateur",
    menu_copy_path: "Copier le chemin",
    menu_rescan: "Réanalyser",
    menu_recycle: "Déplacer vers la Corbeille…",
    menu_delete: "Supprimer définitivement…",
    menu_properties: "Propriétés",
    tab_contents: "Contenu",
    tab_largest: "Plus gros",
    tab_types: "Types",
    col_name: "Nom",
    col_size: "Taille",
    col_percent: "Part",
    col_files: "Fichiers",
    col_modified: "Modifié",
    no_files: "Aucun fichier ici",
    computing: "Calcul…",
    no_ext: "(sans extension)",
    nothing_found: "Rien trouvé",
    search_results: "Résultats de recherche",
    st_scanning: "Analyse",
    st_done: "Terminé",
    st_cancelled: "Arrêté",
    st_idle: "Inactif",
    bg_stop_tip: "Arrêter les analyses en arrière-plan",
    method_walk: "Parcours de dossiers",
    method_demo: "Données de démonstration",
    method_mft: "MFT",
    method_mixed: "MFT + parcours de dossiers",
    method_pending: "Préparation",
    method_tip_admin: "La lecture rapide de la MFT nécessite des droits d’administrateur : « Redémarrer en tant qu’administrateur » dans les paramètres",
    note_not_elevated: "sans droits d’administrateur : impossible de lire la MFT, le lecteur a donc été parcouru dossier par dossier",
    note_no_drive_info: "les informations du lecteur n’ont pas pu être lues, le lecteur a donc été parcouru dossier par dossier",
    note_folder_only: "la MFT n’est lue que pour un lecteur entier, le dossier a donc été parcouru dossier par dossier",
    focus: "Dossier actuel",
    dlg_recycle_title: "Déplacer vers la Corbeille ?",
    dlg_delete_title: "Supprimer définitivement ?",
    dlg_delete_warning: "Les fichiers ne passeront pas par la Corbeille. Cette action est irréversible.",
    dlg_empty_title: "Vider la Corbeille ?",
    dlg_empty_text: "Tous les éléments de la Corbeille seront supprimés définitivement.",
    cancel: "Annuler",
    btn_recycle: "Déplacer vers la Corbeille",
    btn_delete: "Supprimer définitivement",
    btn_empty: "Vider la Corbeille",
    total: "Total",
    toast_copied: "Chemin copié",
    toast_not_recyclable: "Impossible de déplacer vers la Corbeille (suppression définitive uniquement)",
    toast_script_skipped: "Ignoré en mode script",
    toast_error: "Erreur",
    toast_not_found: "Chemin introuvable",
    toast_recycled: "Déplacé vers la Corbeille",
    toast_deleted: "Supprimé",
    toast_busy: "Attendez la fin de l’analyse",
    toast_item_changed: "L’élément a changé après sa sélection (il a été réanalysé), rien n’a donc été supprimé. Réessayez",
    toast_open_link_failed: "Impossible d’ouvrir le lien",
    grp_video: "Vidéo",
    grp_audio: "Audio",
    grp_images: "Images",
    grp_archives: "Archives et images",
    grp_programs: "Programmes",
    grp_documents: "Documents",
    grp_code: "Code et données",
    grp_system: "Système",
    grp_other: "Autre",
    age_day: "aujourd’hui",
    age_week: "semaine",
    age_month: "mois",
    age_year: "an",
    age_3y: "3 ans",
    age_10y: "10 ans",
    legend_unaccounted: "Non comptabilisé / réservé",
    month_short: [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ],
};

pub static EN: Strings = Strings {
    app_name: "RingScan",
    this_pc: "This PC",
    drives: "Drives",
    local_disk: "Local Disk",
    choose_folder: "Choose folder…",
    choose_folder_tip: "Scan any folder",
    recycle_bin: "Recycle Bin",
    empty_bin: "Empty…",
    installed_apps: "Installed apps",
    installed_apps_tip: "Open Settings › Apps › Installed apps",
    unknown: "unknown",
    scan_drive_tip: "Scan drive",

    back_tip: "Back (Alt+Left, Backspace)",
    up_tip: "Up one level (Alt+Up)",
    rescan_tip: "Rescan the current folder (F5)",
    cancel_scan_tip: "Stop scanning",
    search_hint: "Search",
    search_tip: "Search by name in the current folder (Ctrl+F)",
    clear_search_tip: "Clear search (Esc)",
    on_disk: "On disk",
    logical: "Logical",
    size_mode_tip: "Size on disk (compression aware) or logical file size",
    colors_folders: "Folders",
    colors_types: "File types",
    colors_age: "Age",
    color_mode_tip: "Chart colors",
    settings: "Settings",
    language: "Language",
    lang_auto: "System default",
    theme: "Theme",
    theme_system: "System default",
    theme_light: "Light",
    theme_dark: "Dark",
    show_free: "Show free space",
    max_depth: "Rings",
    rings_auto: "Auto",
    rings_auto_tip: "As many rings as fit the window with room for names",
    rings_fixed_tip: "Switch Auto off to choose a number",
    min_arc: "Smallest arc",
    explorer_menu: "Explorer context menu entry",
    explorer_menu_tip: "\"Open in RingScan\" for folders and drives (current user only)",
    run_as_admin: "Restart as administrator",
    run_as_admin_tip: "The fast NTFS scan reads the MFT and needs administrator rights",
    panel_toggle_tip: "Show or hide the panel",
    scan_parent_tip: "Scan this folder",

    support: "Support",
    support_menu: "Support RingScan…",
    support_title: "Support RingScan",
    support_text: "RingScan is free and open source. If it helped you, you can support its development.",
    support_jar: "Monobank jar",
    support_jar_sub: "Card, Apple Pay, Google Pay - any country",
    support_usdt_warn: "Only the TRON (TRC-20) network",
    support_btc_warn: "Only the Bitcoin network",
    support_copy: "Copy address",
    support_copied: "Address copied",
    support_all: "All options on GitHub",
    close: "Close",

    free_space: "Free space",
    unaccounted: "Unaccounted",
    unaccounted_note: "Used space the scan could not see (system or inaccessible data)",
    reserved: "Reserved by Windows",
    reserved_note: "Space Windows keeps in reserve (for updates and NTFS); no files are in it",
    orphaned: "Orphaned files",
    reparse_note: "Junction or symbolic link: contents not counted",
    error_note: "Could not be read completely",
    cloud_note: "Cloud file (only the local part is counted)",
    of_parent: "of parent",
    of_focus: "of current",
    modified: "Modified",
    click_up_tip: "Click to go up one level",
    empty: "Empty",
    nothing_scanned: "Pick a drive or a folder on the left",

    menu_zoom: "Zoom in",
    menu_open: "Open",
    menu_reveal: "Show in Explorer",
    menu_copy_path: "Copy path",
    menu_rescan: "Rescan",
    menu_recycle: "Move to Recycle Bin…",
    menu_delete: "Delete permanently…",
    menu_properties: "Properties",

    tab_contents: "Contents",
    tab_largest: "Largest files",
    tab_types: "File types",
    col_name: "Name",
    col_size: "Size",
    col_percent: "Share",
    col_files: "Files",
    col_modified: "Modified",
    no_files: "No files here",
    computing: "Computing…",
    no_ext: "(no extension)",
    nothing_found: "Nothing found",
    search_results: "Search results",

    st_scanning: "Scanning",
    st_done: "Done",
    st_cancelled: "Stopped",
    st_idle: "Idle",
    bg_stop_tip: "Stop the background scans",
    method_walk: "Folder walk",
    method_demo: "Demo data",
    method_mft: "MFT",
    method_mixed: "MFT + folder walk",
    method_pending: "Preparing",
    method_tip_admin: "Reading the MFT (fast) needs administrator rights: \"Restart as administrator\" in the settings",
    note_not_elevated: "not elevated: the MFT cannot be read, so the drive was walked",
    note_no_drive_info: "the drive information could not be read, so the drive was walked",
    note_folder_only: "the MFT is read for whole drives only, so the folder was walked",
    focus: "Current folder",

    dlg_recycle_title: "Move to Recycle Bin?",
    dlg_delete_title: "Delete permanently?",
    dlg_delete_warning: "The files will bypass the Recycle Bin. This cannot be undone.",
    dlg_empty_title: "Empty the Recycle Bin?",
    dlg_empty_text: "All items in the Recycle Bin will be deleted permanently.",
    cancel: "Cancel",
    btn_recycle: "Move to Recycle Bin",
    btn_delete: "Delete permanently",
    btn_empty: "Empty Recycle Bin",
    total: "Total",

    toast_copied: "Path copied",
    toast_not_recyclable: "Cannot be moved to the Recycle Bin (only deleted permanently)",
    toast_script_skipped: "Skipped in script mode",
    toast_error: "Error",
    toast_not_found: "Path not found",
    toast_recycled: "Moved to the Recycle Bin",
    toast_deleted: "Deleted",
    toast_busy: "Wait until the scan finishes",
    toast_item_changed: "The item changed after it was selected (it was rescanned), so nothing was deleted. Try again",
    toast_open_link_failed: "Could not open the link",

    grp_video: "Video",
    grp_audio: "Audio",
    grp_images: "Images",
    grp_archives: "Archives & images",
    grp_programs: "Programs",
    grp_documents: "Documents",
    grp_code: "Code & data",
    grp_system: "System",
    grp_other: "Other",

    age_day: "today",
    age_week: "week",
    age_month: "month",
    age_year: "year",
    age_3y: "3 years",
    age_10y: "10 years",
    legend_unaccounted: "Unaccounted / reserved",

    month_short: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
};

/// Handle to the active language: the string table plus number helpers.
#[derive(Clone, Copy)]
pub struct Tr {
    pub lang: Lang,
    pub s: &'static Strings,
}

/// Ukrainian plural category of `n`: 0 = one (1, 21), 1 = few (2–4, 22–24),
/// 2 = many (0, 5–20, 25–30, ...).
fn uk_plural(n: u64) -> usize {
    let (m10, m100) = (n % 10, n % 100);
    if m10 == 1 && m100 != 11 {
        0
    } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
        1
    } else {
        2
    }
}

/// The noun forms the count helpers need, one set per language.
struct NounForms {
    uk: [&'static str; 3],
    zh: &'static str,
    es: [&'static str; 2],
    de: [&'static str; 2],
    fr: [&'static str; 2],
    en: [&'static str; 2],
}

impl Tr {
    pub fn new(lang: Lang) -> Tr {
        Tr {
            lang,
            s: match lang {
                Lang::Uk => &UK,
                Lang::Zh => &ZH,
                Lang::Es => &ES,
                Lang::De => &DE,
                Lang::Fr => &FR,
                Lang::En => &EN,
            },
        }
    }

    pub fn size(&self, bytes: u64) -> String {
        format::size(bytes, self.lang)
    }

    /// `1 234 567` (no-break spaces) / `1,234,567`; see the module docs.
    pub fn count(&self, n: u64) -> String {
        format::count(n, self.lang)
    }

    pub fn percent(&self, ratio: f64) -> String {
        format::percent(ratio, self.lang)
    }

    /// "N noun" with the right plural form.
    fn counted(&self, n: u64, forms: NounForms) -> String {
        let word = match self.lang {
            Lang::Uk => forms.uk[uk_plural(n)],
            Lang::Zh => forms.zh,
            Lang::Es => forms.es[usize::from(n != 1)],
            Lang::De => forms.de[usize::from(n != 1)],
            Lang::Fr => forms.fr[usize::from(n != 1)],
            Lang::En => forms.en[usize::from(n != 1)],
        };
        format!("{} {}", self.count(n), word)
    }

    pub fn n_files(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: ["файл", "файли", "файлів"],
                zh: "个文件",
                es: ["archivo", "archivos"],
                de: ["Datei", "Dateien"],
                fr: ["fichier", "fichiers"],
                en: ["file", "files"],
            },
        )
    }

    pub fn n_folders(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: ["папка", "папки", "папок"],
                zh: "个文件夹",
                es: ["carpeta", "carpetas"],
                de: ["Ordner", "Ordner"],
                fr: ["dossier", "dossiers"],
                en: ["folder", "folders"],
            },
        )
    }

    pub fn n_items(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: ["об'єкт", "об'єкти", "об'єктів"],
                zh: "个项目",
                es: ["elemento", "elementos"],
                de: ["Element", "Elemente"],
                fr: ["élément", "éléments"],
                en: ["item", "items"],
            },
        )
    }

    /// Tooltip title of a Rest arc.
    pub fn n_smaller_items(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: [
                    "дрібніший елемент",
                    "дрібніші елементи",
                    "дрібніших елементів",
                ],
                zh: "个较小项目",
                es: ["elemento más pequeño", "elementos más pequeños"],
                de: ["kleineres Element", "kleinere Elemente"],
                fr: ["élément plus petit", "éléments plus petits"],
                en: ["smaller item", "smaller items"],
            },
        )
    }

    pub fn n_drives(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: ["диск", "диски", "дисків"],
                zh: "个驱动器",
                es: ["unidad", "unidades"],
                de: ["Laufwerk", "Laufwerke"],
                fr: ["lecteur", "lecteurs"],
                en: ["drive", "drives"],
            },
        )
    }

    pub fn and_more(&self, n: u64) -> String {
        match self.lang {
            Lang::Uk => format!("…і ще {}", self.count(n)),
            Lang::Zh => format!("…还有 {} 项", self.count(n)),
            Lang::Es => format!("…y {} más", self.count(n)),
            Lang::De => format!("…und {} weitere", self.count(n)),
            Lang::Fr => format!("…et {} de plus", self.count(n)),
            Lang::En => format!("…and {} more", self.count(n)),
        }
    }

    pub fn free_of(&self, free: u64, total: u64) -> String {
        match self.lang {
            Lang::Uk => format!("{} вільно з {}", self.size(free), self.size(total)),
            Lang::Zh => format!("{} 可用，共 {}", self.size(free), self.size(total)),
            Lang::Es => format!("{} libres de {}", self.size(free), self.size(total)),
            Lang::De => format!("{} frei von {}", self.size(free), self.size(total)),
            Lang::Fr => format!("{} libres sur {}", self.size(free), self.size(total)),
            Lang::En => format!("{} free of {}", self.size(free), self.size(total)),
        }
    }

    /// Free space under the size in the chart's center disc.
    pub fn free(&self, free: u64) -> String {
        match self.lang {
            Lang::Uk => format!("вільно {}", self.size(free)),
            Lang::Zh => format!("可用 {}", self.size(free)),
            Lang::Es => format!("{} libres", self.size(free)),
            Lang::De => format!("{} frei", self.size(free)),
            Lang::Fr => format!("{} libres", self.size(free)),
            Lang::En => format!("{} free", self.size(free)),
        }
    }

    pub fn used(&self, used: u64) -> String {
        match self.lang {
            Lang::Uk => format!("зайнято {}", self.size(used)),
            Lang::Zh => format!("已用 {}", self.size(used)),
            Lang::Es => format!("{} usados", self.size(used)),
            Lang::De => format!("{} belegt", self.size(used)),
            Lang::Fr => format!("{} utilisés", self.size(used)),
            Lang::En => format!("{} used", self.size(used)),
        }
    }

    pub fn files_per_sec(&self, rate: u64) -> String {
        match self.lang {
            Lang::Uk => format!("{} файлів/с", self.count(rate)),
            Lang::Zh => format!("{} 个文件/秒", self.count(rate)),
            Lang::Es => format!("{} archivos/s", self.count(rate)),
            Lang::De => format!("{} Dateien/s", self.count(rate)),
            Lang::Fr => format!("{} fichiers/s", self.count(rate)),
            Lang::En => format!("{} files/s", self.count(rate)),
        }
    }

    /// "MFT 45 %" while the master file table is read.
    pub fn mft_progress(&self, done: u64, total: u64) -> String {
        let ratio = if total > 0 {
            done as f64 / total as f64
        } else {
            0.0
        };
        format!("MFT {}", self.percent(ratio.min(1.0)))
    }

    /// Status bar: scans still running in the background (in memory, not
    /// shown).
    pub fn n_background(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: ["сканування у фоні", "сканування у фоні", "сканувань у фоні"],
                zh: "个后台扫描",
                es: ["análisis en segundo plano", "análisis en segundo plano"],
                de: ["Scan im Hintergrund", "Scans im Hintergrund"],
                fr: ["analyse en arrière-plan", "analyses en arrière-plan"],
                en: ["scan in the background", "scans in the background"],
            },
        )
    }

    pub fn n_errors(&self, n: u64) -> String {
        self.counted(
            n,
            NounForms {
                uk: ["помилка", "помилки", "помилок"],
                zh: "个错误",
                es: ["error", "errores"],
                de: ["Fehler", "Fehler"],
                fr: ["erreur", "erreurs"],
                en: ["error", "errors"],
            },
        )
    }

    pub fn threads(&self, n: usize) -> String {
        self.counted(
            n as u64,
            NounForms {
                uk: ["потік", "потоки", "потоків"],
                zh: "个线程",
                es: ["hilo", "hilos"],
                de: ["Thread", "Threads"],
                fr: ["thread", "threads"],
                en: ["thread", "threads"],
            },
        )
    }

    pub fn n_results(&self, n: u64, capped: bool) -> String {
        let plus = if capped { "+" } else { "" };
        format!("{}{plus}", self.count(n))
    }

    /// The engine's reason for walking a drive (or for an MFT failure), in
    /// the UI language.
    pub fn unit_note(&self, note: &ringscan_engine::UnitNote) -> String {
        use ringscan_engine::UnitNote;
        match note {
            UnitNote::NotElevated => self.s.note_not_elevated.to_string(),
            UnitNote::NoDriveInfo => self.s.note_no_drive_info.to_string(),
            UnitNote::FolderOnly => self.s.note_folder_only.to_string(),
            UnitNote::NotNtfs { letter, fs } => match (self.lang, fs.is_empty()) {
                (Lang::Uk, false) => {
                    format!(
                        "{letter}: має файлову систему {fs}, а не NTFS, тому диск прочитано обходом папок"
                    )
                }
                (Lang::Uk, true) => {
                    format!(
                        "{letter}: має невідому файлову систему, тому диск прочитано обходом папок"
                    )
                }
                (Lang::Zh, false) => {
                    format!("{letter}：文件系统为 {fs}，而非 NTFS，因此已改为遍历文件夹扫描磁盘")
                }
                (Lang::Zh, true) => {
                    format!("{letter}：文件系统未知，因此已改为遍历文件夹扫描磁盘")
                }
                (Lang::Es, false) => {
                    format!(
                        "{letter}: usa el sistema de archivos {fs}, no NTFS, así que se recorrió la unidad"
                    )
                }
                (Lang::Es, true) => {
                    format!(
                        "{letter}: tiene un sistema de archivos desconocido, así que se recorrió la unidad"
                    )
                }
                (Lang::De, false) => {
                    format!(
                        "{letter}: verwendet das Dateisystem {fs}, nicht NTFS, daher wurde das Laufwerk per Ordnerdurchlauf gelesen"
                    )
                }
                (Lang::De, true) => {
                    format!(
                        "{letter}: hat ein unbekanntes Dateisystem, daher wurde das Laufwerk per Ordnerdurchlauf gelesen"
                    )
                }
                (Lang::Fr, false) => {
                    format!(
                        "{letter} : utilise le système de fichiers {fs}, pas NTFS, le disque a donc été parcouru"
                    )
                }
                (Lang::Fr, true) => {
                    format!(
                        "{letter} : possède un système de fichiers inconnu, le disque a donc été parcouru"
                    )
                }
                (Lang::En, false) => {
                    format!("{letter}: is {fs}, not NTFS, so the drive was walked")
                }
                (Lang::En, true) => {
                    format!("{letter}: has an unknown file system, so the drive was walked")
                }
            },
            // The error text comes from the OS, in its language.
            UnitNote::MftFailed(e) => match self.lang {
                Lang::Uk => {
                    format!("не вдалося прочитати MFT ({e}), тому диск прочитано обходом папок")
                }
                Lang::Zh => {
                    format!("无法读取 MFT（{e}），因此已改为遍历文件夹扫描磁盘")
                }
                Lang::Es => {
                    format!("no se pudo leer la MFT ({e}), así que se recorrió la unidad")
                }
                Lang::De => {
                    format!(
                        "die MFT konnte nicht gelesen werden ({e}), daher wurde das Laufwerk per Ordnerdurchlauf gelesen"
                    )
                }
                Lang::Fr => {
                    format!("impossible de lire la MFT ({e}), le disque a donc été parcouru")
                }
                Lang::En => format!("the MFT could not be read ({e}), so the drive was walked"),
            },
        }
    }

    /// Toast for a link the shell could not open, with ShellExecute's
    /// error code when there is one.
    pub fn open_link_failed(&self, code: Option<u32>) -> String {
        let s = self.s.toast_open_link_failed;
        match (code, self.lang) {
            (Some(c), Lang::Uk) => format!("{s} (код {c})"),
            (Some(c), Lang::Zh) => format!("{s}（代码 {c}）"),
            (Some(c), Lang::Es) => format!("{s} (código {c})"),
            (Some(c), Lang::De) => format!("{s} (Code {c})"),
            (Some(c), Lang::Fr) => format!("{s} (code {c})"),
            (Some(c), Lang::En) => format!("{s} (code {c})"),
            (None, _) => s.to_string(),
        }
    }

    /// "0,30°" / "0.30°": an angle with two decimals (the settings' smallest
    /// arc).
    pub fn degrees(&self, v: f64) -> String {
        let number = format!("{v:.2}");
        match self.lang {
            Lang::Uk | Lang::Es | Lang::De | Lang::Fr => {
                format!("{}°", number.replace('.', ","))
            }
            Lang::En | Lang::Zh => format!("{number}°"),
        }
    }

    /// A number typed into a slider's text field, with a decimal comma or
    /// point and an optional unit sign: "0,3", "0.3°", " 1,5 ° ".
    pub fn parse_decimal(text: &str) -> Option<f64> {
        let t = text.trim().trim_end_matches('°').trim().replace(',', ".");
        t.parse().ok().filter(|v: &f64| v.is_finite())
    }

    /// "12 бер. 2024" / "15 nov. 2026" / "15. Nov. 2026" /
    /// "2026年11月15日" / "Mar 12, 2024" for a *local* wall-clock time in
    /// seconds since 1970 (`platform::local_time` of a unix time), so the day
    /// is the one Explorer shows.
    pub fn date(&self, local: i64) -> String {
        if local <= 0 {
            return "—".into();
        }
        let (y, m, d) = civil_from_days(local.div_euclid(86_400));
        let mon = self.s.month_short[(m - 1) as usize];
        match self.lang {
            Lang::Uk | Lang::Es | Lang::Fr => format!("{d} {mon} {y}"),
            Lang::Zh => format!("{y}年{mon}{d}日"),
            Lang::De => format!("{d}. {mon} {y}"),
            Lang::En => format!("{mon} {d}, {y}"),
        }
    }

    /// Compact numeric date for table cells: "12.03.2024" / "2024-03-12";
    /// takes a local time like [`Tr::date`].
    pub fn short_date(&self, local: i64) -> String {
        if local <= 0 {
            return "—".into();
        }
        let (y, m, d) = civil_from_days(local.div_euclid(86_400));
        match self.lang {
            Lang::Uk | Lang::De => format!("{d:02}.{m:02}.{y}"),
            Lang::Es | Lang::Fr => format!("{d:02}/{m:02}/{y}"),
            Lang::En | Lang::Zh => format!("{y}-{m:02}-{d:02}"),
        }
    }

    /// "1:05" / "12:34:56" elapsed time.
    pub fn duration(&self, secs: u64) -> String {
        let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
        if h > 0 {
            format!("{h}:{m:02}:{s:02}")
        } else {
            format!("{m}:{s:02}")
        }
    }
}

/// Days since 1970-01-01 → (year, month 1..=12, day 1..=31), proleptic
/// Gregorian (Howard Hinnant's `civil_from_days`).
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every engine note reads in the UI language (the Ukrainian UI used to
    /// show all but one of them in English).
    #[test]
    fn unit_notes_are_localized() {
        use ringscan_engine::UnitNote;
        let notes = [
            UnitNote::NotElevated,
            UnitNote::NotNtfs {
                letter: 'G',
                fs: "FAT32".into(),
            },
            UnitNote::NotNtfs {
                letter: 'E',
                fs: String::new(),
            },
            UnitNote::NoDriveInfo,
            UnitNote::MftFailed("Відмовлено в доступі. (os error 5)".into()),
            UnitNote::FolderOnly,
        ];
        let (uk, en) = (Tr::new(Lang::Uk), Tr::new(Lang::En));
        let new = [
            Tr::new(Lang::Zh),
            Tr::new(Lang::Es),
            Tr::new(Lang::De),
            Tr::new(Lang::Fr),
        ];
        for n in &notes {
            let english = n.to_string();
            {
                let u = uk.unit_note(n);
                assert!(u.chars().any(|c| ('а'..='я').contains(&c)), "{u}");
                assert!(!u.contains("walked") && !u.contains("not NTFS"), "{u}");
                assert_ne!(u, english);
            }
            for t in new {
                assert_ne!(t.unit_note(n), english);
            }
            assert!(en.unit_note(n).is_ascii() || matches!(n, UnitNote::MftFailed(_)));
        }
        assert!(uk.unit_note(&notes[1]).starts_with("G: "));
        assert!(uk.unit_note(&notes[1]).contains("FAT32"));
        assert_eq!(
            uk.open_link_failed(Some(31)),
            "Не вдалося відкрити посилання (код 31)"
        );
        assert_eq!(
            Tr::new(Lang::Zh).open_link_failed(Some(31)),
            "无法打开链接（代码 31）"
        );
        assert_eq!(
            Tr::new(Lang::Es).open_link_failed(Some(31)),
            "No se pudo abrir el enlace (código 31)"
        );
        assert_eq!(
            Tr::new(Lang::De).open_link_failed(Some(31)),
            "Link konnte nicht geöffnet werden (Code 31)"
        );
        assert_eq!(
            Tr::new(Lang::Fr).open_link_failed(Some(31)),
            "Impossible d’ouvrir le lien (code 31)"
        );
        assert_eq!(en.open_link_failed(None), "Could not open the link");
    }

    #[test]
    fn plurals() {
        let t = Tr::new(Lang::Uk);
        assert_eq!(t.n_files(1), "1 файл");
        assert_eq!(t.n_files(3), "3 файли");
        assert_eq!(t.n_files(11), "11 файлів");
        assert_eq!(t.n_files(21), "21 файл");
        assert_eq!(t.n_files(112), "112 файлів");
        let e = Tr::new(Lang::En);
        assert_eq!(e.n_files(1), "1 file");
        assert_eq!(e.n_files(2), "2 files");
        assert_eq!(t.n_background(2), "2 сканування у фоні");
        assert_eq!(t.n_background(5), "5 сканувань у фоні");
        assert_eq!(e.n_background(1), "1 scan in the background");
        let zh = Tr::new(Lang::Zh);
        assert_eq!(zh.n_files(1), "1 个文件");
        assert_eq!(zh.n_files(3), "3 个文件");
        assert_eq!(zh.n_folders(2), "2 个文件夹");
        assert_eq!(zh.n_background(2), "2 个后台扫描");
        let es = Tr::new(Lang::Es);
        assert_eq!(es.n_files(1), "1 archivo");
        assert_eq!(es.n_files(2), "2 archivos");
        assert_eq!(es.n_folders(2), "2 carpetas");
        assert_eq!(es.n_background(2), "2 análisis en segundo plano");
        let de = Tr::new(Lang::De);
        assert_eq!(de.n_files(1), "1 Datei");
        assert_eq!(de.n_files(2), "2 Dateien");
        assert_eq!(de.n_folders(2), "2 Ordner");
        assert_eq!(de.n_background(2), "2 Scans im Hintergrund");
        let fr = Tr::new(Lang::Fr);
        assert_eq!(fr.n_files(1), "1 fichier");
        assert_eq!(fr.n_files(2), "2 fichiers");
        assert_eq!(fr.n_folders(2), "2 dossiers");
        assert_eq!(fr.n_background(2), "2 analyses en arrière-plan");
    }

    /// Every count helper groups thousands, in every plural form (the
    /// "few" form, 2-4 / 22-24 but not 12-14, once looked ungrouped).
    #[test]
    fn counts_grouped_in_all_plural_forms() {
        let (uk, en) = (Tr::new(Lang::Uk), Tr::new(Lang::En));
        let cases: [(u64, &str, &str, &str); 16] = [
            (0, "0", "файлів", "files"),
            (1, "1", "файл", "file"),
            (2, "2", "файли", "files"),
            (4, "4", "файли", "files"),
            (5, "5", "файлів", "files"),
            (11, "11", "файлів", "files"),
            (12, "12", "файлів", "files"),
            (14, "14", "файлів", "files"),
            (21, "21", "файл", "files"),
            (22, "22", "файли", "files"),
            (25, "25", "файлів", "files"),
            (1_001, "1 001", "файл", "files"),
            (909_535, "909 535", "файлів", "files"),
            (917_152, "917 152", "файли", "files"),
            (1_137_193, "1 137 193", "файли", "files"),
            (1_000_000_000_012, "1 000 000 000 012", "файлів", "files"),
        ];
        for (n, digits, uk_word, en_word) in cases {
            let uk_num = digits.replace(' ', "\u{A0}");
            let en_num = digits.replace(' ', ",");
            assert_eq!(uk.count(n), uk_num, "{n}");
            assert_eq!(en.count(n), en_num, "{n}");
            assert_eq!(uk.n_files(n), format!("{uk_num} {uk_word}"), "{n}");
            assert_eq!(en.n_files(n), format!("{en_num} {en_word}"), "{n}");
            // The other helpers share the number.
            for text in [
                uk.n_folders(n),
                uk.n_items(n),
                uk.n_smaller_items(n),
                uk.n_drives(n),
                uk.n_errors(n),
                uk.n_background(n),
                uk.files_per_sec(n),
                uk.and_more(n),
                uk.n_results(n, true),
            ] {
                assert!(text.contains(&uk_num), "{text:?}");
                assert!(!text.contains('\u{202F}'), "{text:?}");
            }
            for text in [
                en.n_folders(n),
                en.n_items(n),
                en.n_smaller_items(n),
                en.n_drives(n),
                en.n_errors(n),
                en.n_background(n),
                en.files_per_sec(n),
                en.and_more(n),
                en.n_results(n, false),
            ] {
                assert!(text.contains(&en_num), "{text:?}");
            }
        }
        assert_eq!(uk.n_folders(316_454), "316\u{A0}454 папки");
        assert_eq!(uk.n_folders(1_000_001), "1\u{A0}000\u{A0}001 папка");
        assert_eq!(uk.threads(12), "12 потоків");
        assert_eq!(en.threads(1), "1 thread");
    }

    #[test]
    fn new_language_counts_group_thousands() {
        let (zh, es, de, fr) = (
            Tr::new(Lang::Zh),
            Tr::new(Lang::Es),
            Tr::new(Lang::De),
            Tr::new(Lang::Fr),
        );
        assert_eq!(zh.n_files(1_234_567), "1,234,567 个文件");
        assert_eq!(zh.n_folders(1_000_001), "1,000,001 个文件夹");
        assert_eq!(zh.files_per_sec(1_234_567), "1,234,567 个文件/秒");
        assert_eq!(zh.and_more(1_234_567), "…还有 1,234,567 项");
        assert_eq!(es.n_files(1_234_567), "1.234.567 archivos");
        assert_eq!(es.n_folders(316_454), "316.454 carpetas");
        assert_eq!(es.files_per_sec(1_234_567), "1.234.567 archivos/s");
        assert_eq!(es.and_more(1_234_567), "…y 1.234.567 más");
        assert_eq!(de.n_files(1_234_567), "1.234.567 Dateien");
        assert_eq!(de.n_folders(316_454), "316.454 Ordner");
        assert_eq!(de.files_per_sec(1_234_567), "1.234.567 Dateien/s");
        assert_eq!(de.and_more(1_234_567), "…und 1.234.567 weitere");
        assert_eq!(fr.n_files(1_234_567), "1\u{A0}234\u{A0}567 fichiers");
        assert_eq!(fr.n_folders(316_454), "316\u{A0}454 dossiers");
        assert_eq!(
            fr.files_per_sec(1_234_567),
            "1\u{A0}234\u{A0}567 fichiers/s"
        );
        assert_eq!(fr.and_more(1_234_567), "…et 1\u{A0}234\u{A0}567 de plus");
        for t in [zh, es, de, fr] {
            for text in [t.n_background(1_234_567), t.files_per_sec(1_234_567)] {
                assert!(!text.contains('\u{202F}'), "{text:?}");
            }
        }
    }

    #[test]
    fn free_text() {
        let gb = 1u64 << 30;
        assert_eq!(Tr::new(Lang::Uk).free(1178 * gb), "вільно 1,15 ТБ");
        assert_eq!(Tr::new(Lang::Zh).free(1178 * gb), "可用 1.15 TB");
        assert_eq!(Tr::new(Lang::Es).free(1178 * gb), "1,15 TB libres");
        assert_eq!(Tr::new(Lang::De).free(1178 * gb), "1,15 TB frei");
        assert_eq!(Tr::new(Lang::Fr).free(1178 * gb), "1,15 To libres");
        assert_eq!(Tr::new(Lang::En).free(1178 * gb), "1.15 TB free");
    }

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        // 2026-11-14
        assert_eq!(civil_from_days(20_771), (2026, 11, 14));
        let t = Tr::new(Lang::Uk);
        assert_eq!(t.short_date(1_767_225_600), "01.01.2026");
        assert_eq!(Tr::new(Lang::Zh).short_date(1_767_225_600), "2026-01-01");
        assert_eq!(Tr::new(Lang::Es).short_date(1_767_225_600), "01/01/2026");
        assert_eq!(Tr::new(Lang::De).short_date(1_767_225_600), "01.01.2026");
        assert_eq!(Tr::new(Lang::Fr).short_date(1_767_225_600), "01/01/2026");
    }

    #[test]
    fn dates_take_local_time() {
        // 2026-11-14 22:30 UTC is 2026-11-15 00:30 in Kyiv (UTC+2 in
        // winter): Explorer shows the 15th, and so must the date column
        // and the tooltip once the caller applied the zone offset.
        let utc = 1_794_695_400;
        let kyiv = utc + 7_200;
        let (uk, en) = (Tr::new(Lang::Uk), Tr::new(Lang::En));
        let (zh, es, de, fr) = (
            Tr::new(Lang::Zh),
            Tr::new(Lang::Es),
            Tr::new(Lang::De),
            Tr::new(Lang::Fr),
        );
        assert_eq!(uk.short_date(utc), "14.11.2026");
        assert_eq!(uk.short_date(kyiv), "15.11.2026");
        assert_eq!(en.short_date(kyiv), "2026-11-15");
        assert_eq!(uk.date(kyiv), format!("15 {} 2026", UK.month_short[10]));
        assert_eq!(zh.short_date(kyiv), "2026-11-15");
        assert_eq!(zh.date(kyiv), "2026年11月15日");
        assert_eq!(es.short_date(kyiv), "15/11/2026");
        assert_eq!(es.date(kyiv), "15 nov 2026");
        assert_eq!(de.short_date(kyiv), "15.11.2026");
        assert_eq!(de.date(kyiv), "15. Nov. 2026");
        assert_eq!(fr.short_date(kyiv), "15/11/2026");
        assert_eq!(fr.date(kyiv), "15 nov. 2026");
        assert_eq!(en.date(kyiv), "Nov 15, 2026");
    }

    #[test]
    fn degrees_use_the_decimal_separator() {
        assert_eq!(Tr::new(Lang::Uk).degrees(0.3), "0,30°");
        assert_eq!(Tr::new(Lang::Zh).degrees(0.3), "0.30°");
        assert_eq!(Tr::new(Lang::Es).degrees(0.3), "0,30°");
        assert_eq!(Tr::new(Lang::De).degrees(0.3), "0,30°");
        assert_eq!(Tr::new(Lang::Fr).degrees(0.3), "0,30°");
        assert_eq!(Tr::new(Lang::En).degrees(0.3), "0.30°");
        assert_eq!(Tr::new(Lang::Uk).degrees(3.0), "3,00°");
        for text in ["0,3", "0.3", "0,3°", " 0.30 ° "] {
            assert_eq!(Tr::parse_decimal(text), Some(0.3), "{text}");
        }
        assert_eq!(Tr::parse_decimal("abc"), None);
        assert_eq!(Tr::parse_decimal("NaN"), None);
    }
}

/// The separator has to be visible in the real UI font (Windows only:
/// the fonts come from `%WINDIR%\Fonts`).
#[cfg(all(test, windows))]
mod font_tests {
    use eframe::egui::{self, FontId};

    #[test]
    fn group_separator_is_visible_in_the_ui_font() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear();
        let tr = super::Tr::new(ringscan_core::Lang::Uk);
        let sep = tr.count(1_000).chars().nth(1).expect("grouped");
        for font in [FontId::proportional(12.5), crate::theme::semibold(13.0)] {
            ctx.fonts_mut(|f| {
                assert!(f.has_glyph(&font, sep));
                let (w_sep, w_digit) = (f.glyph_width(&font, sep), f.glyph_width(&font, '0'));
                // The narrow no-break space was a quarter of a digit (1.7 px
                // at 12.5 px); a space is about half.
                assert!(w_sep >= 0.45 * w_digit, "{w_sep} vs digit {w_digit}");
            });
        }
    }
}
