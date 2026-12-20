pub mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_ocr_info,
            commands::read_pdf_file_base64,
            commands::convert_pdf_path,
            commands::convert_pdf_bytes,
            commands::export_markdown,
            commands::export_zip,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
