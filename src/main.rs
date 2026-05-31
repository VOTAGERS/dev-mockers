mod templates;

use console::Style;
use dialoguer::{Select, theme::ColorfulTheme};

const ASCII_ART: &str = r#"
__      ______ _______       _____ ______ _____   _____ 
\ \    / / __ \__   __|/\   / ____|  ____|  __ \ / ____|
 \ \  / / |  | | | |  /  \ | |  __| |__  | |__) | (___  
  \ \/ /| |  | | | | / /\ \| | |_ |  __| |  _  / \___ \ 
   \  / | |__| | | |/ ____ \ |__| | |____| | \ \ ____) |
    \/   \____/  |_/_/    \_\_____|______|_|  \_\_____/ 
                                                        
                  by imurra
"#;

fn main() {
    let cyan = Style::new().cyan();
    println!("{}", cyan.apply_to(ASCII_ART));

    let selections = &[
        "Data Processor",
        "File Manager",
        "System Monitor",
        "gRPC Mock Generator (Go)",
        "Go gRPC Mock Project",
        "Rust gRPC Mock Project",
        "Exit",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a tool template to run")
        .default(0)
        .items(&selections[..])
        .interact()
        .unwrap();

    match selection {
        0 => templates::data_processor::run(),
        1 => templates::file_manager::run(),
        2 => templates::system_monitor::run(),
        3 => templates::grpc_mock_gen::run(),
        4 => templates::go_grpc_mock::run(),
        5 => templates::rust_grpc_mock::run(),
        6 => println!("Exiting..."),
        _ => unreachable!(),
    }
}
