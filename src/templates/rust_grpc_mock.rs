use dialoguer::{Input, theme::ColorfulTheme};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub fn run() {
    println!("--- Rust gRPC Mock Project Generator (Unary CRUD) ---");

    let project_name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Project Name")
        .default("grpc-mock-service".to_string())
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

    let status = Command::new("cargo")
        .arg("new")
        .arg("--bin")
        .arg(&path)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("Successfully initialized cargo project.");
            setup_project_contents(&path, &project_name, &service_name);
        }
        _ => {
            println!("Failed to initialize cargo project.");
        }
    }
}

fn setup_project_contents(path: &PathBuf, project_name: &str, service_name: &str) {
    let service_lower = service_name.to_lowercase();
    let service_pascal = service_name;

    // 2. Update Cargo.toml
    let cargo_toml_path = path.join("Cargo.toml");
    let cargo_toml_content = format!(
        r#"[package]
name = "{project_name}"
version = "0.1.0"
edition = "2021"

[dependencies]
tonic = "0.10"
prost = "0.12"
tokio = {{ version = "1.0", features = ["full"] }}

[build-dependencies]
tonic-build = "0.10"
"#
    );
    fs::write(cargo_toml_path, cargo_toml_content).expect("Failed to write Cargo.toml");

    // 3. Create proto directory and file
    let proto_dir = path.join("proto");
    fs::create_dir_all(&proto_dir).expect("Failed to create proto directory");

    let proto_content = format!(
        r#"syntax = "proto3";
package {service_lower};

service {service_pascal}Service {{
    rpc Create (Create{service_pascal}Request) returns (Create{service_pascal}Response);
    rpc Get (Get{service_pascal}Request) returns (Get{service_pascal}Response);
    rpc Update (Update{service_pascal}Request) returns (Update{service_pascal}Response);
    rpc Delete (Delete{service_pascal}Request) returns (Delete{service_pascal}Response);
    rpc List (List{service_pascal}Request) returns (List{service_pascal}Response);
}}

message {service_pascal} {{
    string id = 1;
    string name = 2;
}}

message Create{service_pascal}Request {{
    string name = 1;
}}

message Create{service_pascal}Response {{
    {service_pascal} data = 1;
}}

message Get{service_pascal}Request {{
    string id = 1;
}}

message Get{service_pascal}Response {{
    {service_pascal} data = 1;
}}

message Update{service_pascal}Request {{
    string id = 1;
    string name = 2;
}}

message Update{service_pascal}Response {{
    {service_pascal} data = 1;
}}

message Delete{service_pascal}Request {{
    string id = 1;
}}

message Delete{service_pascal}Response {{
    bool success = 1;
}}

message List{service_pascal}Request {{
}}

message List{service_pascal}Response {{
    repeated {service_pascal} items = 1;
}}
"#
    );
    fs::write(
        proto_dir.join(format!("{}.proto", service_lower)),
        proto_content,
    )
    .expect("Failed to write proto file");

    // 4. Create build.rs
    let build_rs_content = format!(
        r#"fn main() -> Result<(), Box<dyn std::error::Error>> {{
    tonic_build::compile_protos("proto/{}.proto")?;
    Ok(())
}}
"#,
        service_lower
    );
    fs::write(path.join("build.rs"), build_rs_content).expect("Failed to write build.rs");

    // 5. Update src/main.rs
    let main_rs_content = format!(
        r#"use tonic::{{transport::Server, Request, Response, Status}};
use {service_lower}::{service_lower}_server::{{{service_pascal}Service, {service_pascal}ServiceServer}};
use {service_lower}::{{{service_pascal}, Create{service_pascal}Request, Create{service_pascal}Response, 
    Get{service_pascal}Request, Get{service_pascal}Response, 
    Update{service_pascal}Request, Update{service_pascal}Response, 
    Delete{service_pascal}Request, Delete{service_pascal}Response, 
    List{service_pascal}Request, List{service_pascal}Response}};

pub mod {service_lower} {{
    tonic::include_proto!("{service_lower}");
}}

#[derive(Debug, Default)]
pub struct My{service_pascal}Service {{}}

#[tonic::async_trait]
impl {service_pascal}Service for My{service_pascal}Service {{
    async fn create(&self, request: Request<Create{service_pascal}Request>) -> Result<Response<Create{service_pascal}Response>, Status> {{
        let req = request.into_inner();
        println!("Create request: {{:?}}", req);
        Ok(Response::new(Create{service_pascal}Response {{
            data: Some({service_pascal} {{
                id: "1".into(),
                name: req.name,
            }}),
        }}))
    }}

    async fn get(&self, request: Request<Get{service_pascal}Request>) -> Result<Response<Get{service_pascal}Response>, Status> {{
        let req = request.into_inner();
        println!("Get request: {{:?}}", req);
        Ok(Response::new(Get{service_pascal}Response {{
            data: Some({service_pascal} {{
                id: req.id,
                name: "Mock Item".into(),
            }}),
        }}))
    }}

    async fn update(&self, request: Request<Update{service_pascal}Request>) -> Result<Response<Update{service_pascal}Response>, Status> {{
        let req = request.into_inner();
        println!("Update request: {{:?}}", req);
        Ok(Response::new(Update{service_pascal}Response {{
            data: Some({service_pascal} {{
                id: req.id,
                name: req.name,
            }}),
        }}))
    }}

    async fn delete(&self, request: Request<Delete{service_pascal}Request>) -> Result<Response<Delete{service_pascal}Response>, Status> {{
        let req = request.into_inner();
        println!("Delete request: {{:?}}", req);
        Ok(Response::new(Delete{service_pascal}Response {{
            success: true,
        }}))
    }}

    async fn list(&self, _request: Request<List{service_pascal}Request>) -> Result<Response<List{service_pascal}Response>, Status> {{
        println!("List request");
        Ok(Response::new(List{service_pascal}Response {{
            items: vec![
                {service_pascal} {{ id: "1".into(), name: "Mock 1".into() }},
                {service_pascal} {{ id: "2".into(), name: "Mock 2".into() }},
            ],
        }}))
    }}
}}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {{
    let addr = "[::1]:50051".parse()?;
    let service = My{service_pascal}Service::default();

    println!("{service_pascal}Service listening on {{}}", addr);

    Server::builder()
        .add_service({service_pascal}ServiceServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}}
"#
    );
    fs::write(path.join("src/main.rs"), main_rs_content).expect("Failed to write src/main.rs");

    println!(
        "\nProject '{}' with {}Service created successfully!",
        project_name, service_name
    );
    println!("Includes Unary CRUD methods: Create, Get, Update, Delete, List");
    println!("To run: cd {:?} && cargo run", path);
}
