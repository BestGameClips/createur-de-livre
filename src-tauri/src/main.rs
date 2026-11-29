#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{fs,io::Write,path::Path};
#[tauri::command]
fn save_book(path:String, data:String)->Result<(),String>{
 let p=Path::new(&path);
 if p.extension().and_then(|s|s.to_str())!=Some("bookstudio"){return Err("Extension invalide".into())}
 let dir=p.parent().ok_or("Dossier invalide")?;
 let mut tmp=tempfile::NamedTempFile::new_in(dir).map_err(|e|e.to_string())?;
 tmp.write_all(data.as_bytes()).map_err(|e|e.to_string())?;
 tmp.as_file().sync_all().map_err(|e|e.to_string())?;
 if p.exists(){fs::copy(p,p.with_extension("bookstudio.bak")).map_err(|e|e.to_string())?;}
 tmp.persist(p).map_err(|e|e.to_string())?;
 Ok(())
}
#[tauri::command]
fn open_book(path:String)->Result<String,String>{
 if Path::new(&path).extension().and_then(|s|s.to_str())!=Some("bookstudio"){return Err("Extension invalide".into())}
 fs::read_to_string(path).map_err(|e|e.to_string())
}
fn main(){
 tauri::Builder::default().plugin(tauri_plugin_dialog::init()).plugin(tauri_plugin_updater::Builder::new().build()).plugin(tauri_plugin_process::init()).invoke_handler(tauri::generate_handler![save_book,open_book]).run(tauri::generate_context!()).expect("BookStudio");
}
