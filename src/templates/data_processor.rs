use dialoguer::{Input, theme::ColorfulTheme};

pub fn run() {
    println!("--- Data Processor Template ---");
    
    let input: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Enter data to process")
        .interact_text()
        .unwrap();

    println!("Processing: {}...", input);
    // Add processing logic here
}
