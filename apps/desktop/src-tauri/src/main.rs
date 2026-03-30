#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod commands;

use commands::*;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            encrypt_file,
            decrypt_file,
            inspect_file,
            generate_keypair,
            list_databank,
            get_databank_stats,
            delete_from_databank,
            create_workspace,
            open_workspace,
            list_workspace_sequences,
            add_sequence_to_workspace,
            encrypt_text,
            decrypt_text,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
