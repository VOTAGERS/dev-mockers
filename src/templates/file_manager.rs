use dialoguer::{Select, theme::ColorfulTheme};

pub fn run() {
    println!("--- File Manager Template ---");

    let actions = &["List Files", "Create Directory", "Delete File", "Back"];
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a file operation")
        .items(&actions[..])
        .interact()
        .unwrap();

    println!("Executing: {}...", actions[selection]);
}
