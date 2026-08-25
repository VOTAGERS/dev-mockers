# {project_name}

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
