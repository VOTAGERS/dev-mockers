use dialoguer::{Input, theme::ColorfulTheme};
use std::fs;
use std::process::Command;
use std::path::PathBuf;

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
    
    let proto_content = format!(
r#"syntax = "proto3";

package {service_lower};

option go_package = "{project_name}/proto";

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
"#,
        service_lower = service_lower,
        project_name = project_name,
        service_pascal = service_pascal
    );
    fs::write(proto_dir.join(format!("{}.proto", service_lower)), proto_content).expect("Failed to write proto file");

    // 2. Create main.go
    let main_go_content = format!(
r#"package main

import (
	"context"
	"log"
	"net"

	"google.golang.org/grpc"
	"google.golang.org/grpc/reflection"
	pb "{project_name}/proto"
)

type server struct {{
	pb.Unimplemented{service_pascal}ServiceServer
}}

func (s *server) Create(ctx context.Context, req *pb.Create{service_pascal}Request) (*pb.Create{service_pascal}Response, error) {{
	log.Printf("Create request: %v", req)
	return &pb.Create{service_pascal}Response{{
		Data: &pb.{service_pascal}{{
			Id:   "1",
			Name: req.Name,
		}},
	}}, nil
}}

func (s *server) Get(ctx context.Context, req *pb.Get{service_pascal}Request) (*pb.Get{service_pascal}Response, error) {{
	log.Printf("Get request: %v", req)
	return &pb.Get{service_pascal}Response{{
		Data: &pb.{service_pascal}{{
			Id:   req.Id,
			Name: "Mock Item",
		}},
	}}, nil
}}

func (s *server) Update(ctx context.Context, req *pb.Update{service_pascal}Request) (*pb.Update{service_pascal}Response, error) {{
	log.Printf("Update request: %v", req)
	return &pb.Update{service_pascal}Response{{
		Data: &pb.{service_pascal}{{
			Id:   req.Id,
			Name: req.Name,
		}},
	}}, nil
}}

func (s *server) Delete(ctx context.Context, req *pb.Delete{service_pascal}Request) (*pb.Delete{service_pascal}Response, error) {{
	log.Printf("Delete request: %v", req)
	return &pb.Delete{service_pascal}Response{{
		Success: true,
	}}, nil
}}

func (s *server) List(ctx context.Context, req *pb.List{service_pascal}Request) (*pb.List{service_pascal}Response, error) {{
	log.Printf("List request")
	return &pb.List{service_pascal}Response{{
		Items: []*pb.{service_pascal}{{
			{{Id: "1", Name: "Mock 1"}},
			{{Id: "2", Name: "Mock 2"}},
		}},
	}}, nil
}}

func main() {{
	lis, err := net.Listen("tcp", ":50051")
	if err != nil {{
		log.Fatalf("failed to listen: %v", err)
	}}
	s := grpc.NewServer()
	pb.Register{service_pascal}ServiceServer(s, &server{{}})
	reflection.Register(s)
	log.Printf("{service_pascal}Service listening on %v", lis.Addr())
	if err := s.Serve(lis); err != nil {{
		log.Fatalf("failed to serve: %v", err)
	}}
}}
"#,
        project_name = project_name,
        service_pascal = service_pascal
    );
    fs::write(path.join("main.go"), main_go_content).expect("Failed to write main.go");

    // 3. Create Makefile
    let makefile_content = format!(
r#".PHONY: proto
proto:
	protoc --go_out=. --go_opt=paths=source_relative --go-grpc_out=. --go-grpc_opt=paths=source_relative proto/{service_lower}.proto

.PHONY: tidy
tidy:
	go mod tidy

.PHONY: run
run:
	go run main.go
"#, service_lower = service_lower);
    fs::write(path.join("Makefile"), makefile_content).expect("Failed to write Makefile");

    // 4. Create README.md
    let readme_content = format!(
r#"# {project_name}

Go gRPC Mock Service for {service_pascal}Service.

## Prerequisites

- Go 1.18+
- protoc
- protoc-gen-go
- protoc-gen-go-grpc

## Setup

1. Generate gRPC code:
   ```bash
   make proto
   ```

2. Tidy dependencies:
   ```bash
   make tidy
   ```

3. Run the server:
   ```bash
   make run
   ```
"#);
    fs::write(path.join("README.md"), readme_content).expect("Failed to write README.md");

    println!("\nProject '{}' with {}Service created successfully!", project_name, service_name);
    println!("Includes Unary CRUD methods: Create, Get, Update, Delete, List");
    println!("To run: cd {:?} && make proto && make tidy && make run", path);
}
