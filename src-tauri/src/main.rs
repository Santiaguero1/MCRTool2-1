// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn read_mcr_file(path: String) -> Result<String, String> {
    match std::fs::read_to_string(&path) {
        Ok(content) => Ok(content),
        Err(e) => Err(format!("Failed to read file: {}", e)),
    }
}

#[tauri::command]
async fn save_mcr_file(path: String, content: String) -> Result<(), String> {
    match std::fs::write(&path, content) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to save file: {}", e)),
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct FileInfo {
    path: String,
    filename: String,
    content: String,
    size: u64,
}

#[tauri::command]
async fn import_mcr_files(app_handle: tauri::AppHandle) -> Result<Vec<FileInfo>, String> {
    use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
    
    let files = app_handle.dialog()
        .file()
        .add_filter("MCR Files", &["mcr", "gcode", "nc", "txt"])
        .set_title("Select MCR files to import")
        .blocking_pick_files();
    
    match files {
        Some(file_paths) => {
            let mut file_infos = Vec::new();
            
            for file_path in file_paths {
                let path_str = file_path.to_string_lossy().to_string();
                let filename = file_path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                
                match std::fs::read_to_string(&file_path) {
                    Ok(content) => {
                        let metadata = std::fs::metadata(&file_path)
                            .map_err(|e| format!("Failed to get file metadata: {}", e))?;
                        
                        // Validate file size (50MB limit)
                        if metadata.len() > 50 * 1024 * 1024 {
                            return Err(format!("File '{}' exceeds 50MB limit", filename));
                        }
                        
                        // Validate content is readable text
                        if content.contains('\0') {
                            return Err(format!("File '{}' appears to be binary, only text files are allowed", filename));
                        }
                        
                        file_infos.push(FileInfo {
                            path: path_str,
                            filename,
                            content,
                            size: metadata.len(),
                        });
                    }
                    Err(e) => return Err(format!("Failed to read file '{}': {}", filename, e)),
                }
            }
            
            Ok(file_infos)
        }
        None => Ok(Vec::new()), // User cancelled
    }
}

#[tauri::command]
async fn export_mcr_file(app_handle: tauri::AppHandle, filename: String, content: String) -> Result<String, String> {
    use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
    
    // Extract base filename without extension for default name
    let base_name = filename.split('.').next().unwrap_or(&filename);
    let default_name = format!("{}_optimized.mcr", base_name);
    
    let save_path = app_handle.dialog()
        .file()
        .add_filter("MCR Files", &["mcr"])
        .set_file_name(&default_name)
        .set_title("Save optimized MCR file")
        .blocking_save_file();
    
    match save_path {
        Some(path) => {
            let path_str = path.to_string_lossy().to_string();
            match std::fs::write(&path, content) {
                Ok(_) => Ok(path_str),
                Err(e) => Err(format!("Failed to save file: {}", e)),
            }
        }
        None => Err("Save cancelled by user".to_string()),
    }
}

#[tauri::command]
async fn export_comparison_report(app_handle: tauri::AppHandle, filename: String, report_content: String) -> Result<String, String> {
    use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
    
    let base_name = filename.split('.').next().unwrap_or(&filename);
    let default_name = format!("{}_comparison_report.txt", base_name);
    
    let save_path = app_handle.dialog()
        .file()
        .add_filter("Text Files", &["txt"])
        .add_filter("All Files", &["*"])
        .set_file_name(&default_name)
        .set_title("Save comparison report")
        .blocking_save_file();
    
    match save_path {
        Some(path) => {
            let path_str = path.to_string_lossy().to_string();
            match std::fs::write(&path, report_content) {
                Ok(_) => Ok(path_str),
                Err(e) => Err(format!("Failed to save report: {}", e)),
            }
        }
        None => Err("Save cancelled by user".to_string()),
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            greet, 
            read_mcr_file, 
            save_mcr_file,
            import_mcr_files,
            export_mcr_file,
            export_comparison_report
        ])
        .setup(|app| {
            // Hide the default menu bar
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Regular);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}