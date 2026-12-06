use dialoguer::{Input, theme::ColorfulTheme};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub fn run() {
    println!("--- Go gRPC Mock Project Generator (Unary CRUD) ---");

    let project_name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Project Name")
        .default("go-grpc-mock-service".to_string())
        .interact_text()
        .unwrap();

    let service_name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Service Name (e.g., User)")
        .default("User".to_string())
        .interact_text()
        .unwrap();

    let target_path: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Target Directory")
        .default("../".to_string())
        .interact_text()
        .unwrap();

    let mut path = PathBuf::from(target_path);
    path.push(&project_name);

    println!("Creating project at: {:?}", path);

    if !path.exists() {
        fs::create_dir_all(&path).expect("Failed to create project directory");
    }

    // Initialize go module
    let status = Command::new("go")
        .arg("mod")
        .arg("init")
        .arg(&project_name)
        .current_dir(&path)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("Successfully initialized go module.");
            setup_project_contents(&path, &project_name, &service_name);
        }
        _ => {
            println!("Failed to initialize go module. Make sure 'go' is installed.");
            // We can still try to write files even if go mod init fails, or return.
            // But usually go mod init is needed.
            setup_project_contents(&path, &project_name, &service_name);
        }
    }
}

fn setup_project_contents(path: &PathBuf, project_name: &str, service_name: &str) {
    let service_lower = service_name.to_lowercase();
    let service_pascal = service_name;

    // 1. Create proto directory and file
    let proto_dir = path.join("proto");
    fs::create_dir_all(&proto_dir).expect("Failed to create proto directory");

    let proto_content = include_str!("go_grpc_mock/proto.proto")
        .replace("{service_lower}", &service_lower)
        .replace("{project_name}", project_name)
        .replace("{service_pascal}", service_pascal);
    fs::write(
        proto_dir.join(format!("{}.proto", service_lower)),
        proto_content,
    )
    .expect("Failed to write proto file");

    // 2. Create main.go
    let main_go_content = include_str!("go_grpc_mock/main.go")
        .replace("{project_name}", project_name)
        .replace("{service_pascal}", service_pascal);
    fs::write(path.join("main.go"), main_go_content).expect("Failed to write main.go");

    // 3. Create Makefile
    let makefile_content =
        include_str!("go_grpc_mock/Makefile").replace("{service_lower}", &service_lower);
    fs::write(path.join("Makefile"), makefile_content).expect("Failed to write Makefile");

    // 4. Create README.md
    let readme_content = include_str!("go_grpc_mock/README.md")
        .replace("{project_name}", project_name)
        .replace("{service_pascal}", service_pascal);
    fs::write(path.join("README.md"), readme_content).expect("Failed to write README.md");

    println!(
        "\nProject '{}' with {}Service created successfully!",
        project_name, service_name
    );
    println!("Includes Unary CRUD methods: Create, Get, Update, Delete, List");
    println!(
        "To run: cd {:?} && make proto && make tidy && make run",
        path
    );
}
