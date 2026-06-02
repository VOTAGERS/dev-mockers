# votagers-CLI (EXPERIMENTAL)

This is Votagers-cli experimentals is an interactive CLI tool built in Rust that helps developers quickly generate project templates, mock services, and perform automation system tasks. based our votagers-team style architecture pattern

## 🚀 Features

- **Interactive Menu**: Easy-to-use terminal interface using `dialoguer`.
- **gRPC Mock Generator (Go)**: Generate single-file Go gRPC mock stubs.
- **go gRPC Mock Project**: Generate a complete project mocks gRPC service.
- **Rust gRPC Mock Project**: Bootstrap a complete Rust gRPC service with full Unary CRUD (Create, Get, Update, Delete, List) capabilities using `tonic`.
- **Utility Templates**: Includes templates for data processing, file management, and system monitoring.

## 📋 Prerequisites

- **Rust**: Ensure you have the Rust toolchain installed. [Install Rust](https://www.rust-lang.org/tools/install).
- **Protobuf Compiler**: Required for generating gRPC projects.
  - Linux: `sudo apt install -y protobuf-compiler`
  - macOS: `brew install protobuf`

## 🛠️ Installation

Clone the repository and build the project:

```bash
git clone https://github.com/VOTAGERS/dev-mockers.git
cd dev-mockers
cargo build --release
```

To install the binary globally:

```bash
cargo install --path .
```

## 📖 Usage

Run the tool using cargo:

```bash
cargo run
```

Or run the installed binary:

```bash
votagers
```

### Navigating the Menu

Use the **Up/Down arrow keys** to select a template and press **Enter** to execute.

### Available Tools

1.  **gRPC Mock Generator (Go)**
    - Prompts for Service Name and Package Name.
    - Generates a `mock_<service>_server.go` file in the current directory.

2.  **go gRPC Mock Project**
    - Prompts for Project Name, Service Name, and Target Directory.
    - Initializes a full go mod project at the specified path.

3.  **Rust gRPC Mock Project**
    - Prompts for Project Name, Service Name, and Target Directory.
    - Initializes a full Cargo project at the specified path.
    - Includes `Cargo.toml` with dependencies, `build.rs` for proto compilation, and a full CRUD mock implementation in `src/main.rs`.

4.  **Utility Templates (Coming Soon)**
    - **Data Processor**: Simple template for data input and processing.
    - **File Manager**: basic file operations (List, Create, Delete).
    - **System Monitor VPS**: Placeholder for VPS system health checks.
    - **Profiler System** : tuning up votagers servers memory system with automation profiling memory  

## 🛠️ Development

To add a new template:
1. Create a new file in `src/templates/<your_tool>.rs`.
2. Add `pub mod <your_tool>;` to `src/templates/mod.rs`.
3. Register the tool in the `selections` array and `match` block in `src/main.rs`.

## 📄 License
For the longterm development this is designed always grow with time by time by everyone developer community or individuals geek in this whole world, please support this platform in official place https://votagers.or.id

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---
Built with ❤️ by **imurra and votagers core-teams**
