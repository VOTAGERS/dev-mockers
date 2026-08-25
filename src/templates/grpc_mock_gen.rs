// use dialoguer::{Input, theme::ColorfulTheme};
// use std::fs;

// pub fn run() {
//     println!("--- gRPC Mock Generator (Go) ---");
    
//     let service_name: String = Input::with_theme(&ColorfulTheme::default())
//         .with_prompt("Service Name (e.g. Greeter)")
//         .interact_text()
//         .unwrap();

//     let package_name: String = Input::with_theme(&ColorfulTheme::default())
//         .with_prompt("Go Package Name")
//         .default("main".to_string())
//         .interact_text()
//         .unwrap();

//     let mock_content = format!(
// r#"package {package_name}

// import (
// 	"context"
// )

// // Mock{service_name}Server is a simple mock implementation of {service_name}Server.
// type Mock{service_name}Server struct {{
// }}

// // Add your service methods here to satisfy the {service_name}Server interface.
// // Example:
// // func (m *Mock{service_name}Server) SayHello(ctx context.Context, req *HelloRequest) (*HelloReply, error) {{
// // 	return &HelloReply{{Message: "Mock Hello"}}, nil
// // }}
// "#,
//         package_name = package_name,
//         service_name = service_name
//     );

//     let filename = format!("mock_{}_server.go", service_name.to_lowercase());
    
//     match fs::write(&filename, mock_content) {
//         Ok(_) => println!("Successfully generated {}!", filename),
//         Err(e) => println!("Failed to write file: {}", e),
//     }
// }
