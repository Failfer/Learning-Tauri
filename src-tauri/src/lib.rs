#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    //invokes our get_user command
    .invoke_handler(tauri::generate_handler![get_user, get_random_quote])

    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

#[tauri::command]
fn get_user(){
    println!("Don't you forgeeeeeeeeeeet (doxes you)")
}

#[tauri::command]
fn get_random_quote(){
  println!("What is a scientist after all? It is a curious man looking through a keyhole, the keyhole of nature, trying to know what's going on. -Jacques Yves Cousteau")
}