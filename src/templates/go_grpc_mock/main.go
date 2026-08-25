package main

import (
	"context"
	"log"
	"net"

	"google.golang.org/grpc"
	"google.golang.org/grpc/reflection"
	pb "{project_name}/proto"
)

type server struct {
	pb.Unimplemented{service_pascal}ServiceServer
}

func (s *server) Create(ctx context.Context, req *pb.Create{service_pascal}Request) (*pb.Create{service_pascal}Response, error) {
	log.Printf("Create request: %v", req)
	return &pb.Create{service_pascal}Response{
		Data: &pb.{service_pascal}{
			Id:   "1",
			Name: req.Name,
		},
	}, nil
}

func (s *server) Get(ctx context.Context, req *pb.Get{service_pascal}Request) (*pb.Get{service_pascal}Response, error) {
	log.Printf("Get request: %v", req)
	return &pb.Get{service_pascal}Response{
		Data: &pb.{service_pascal}{
			Id:   req.Id,
			Name: "Mock Item",
		},
	}, nil
}

func (s *server) Update(ctx context.Context, req *pb.Update{service_pascal}Request) (*pb.Update{service_pascal}Response, error) {
	log.Printf("Update request: %v", req)
	return &pb.Update{service_pascal}Response{
		Data: &pb.{service_pascal}{
			Id:   req.Id,
			Name: req.Name,
		},
	}, nil
}

func (s *server) Delete(ctx context.Context, req *pb.Delete{service_pascal}Request) (*pb.Delete{service_pascal}Response, error) {
	log.Printf("Delete request: %v", req)
	return &pb.Delete{service_pascal}Response{
		Success: true,
	}, nil
}

func (s *server) List(ctx context.Context, req *pb.List{service_pascal}Request) (*pb.List{service_pascal}Response, error) {
	log.Printf("List request")
	return &pb.List{service_pascal}Response{
		Items: []*pb.{service_pascal}{
			{Id: "1", Name: "Mock 1"},
			{Id: "2", Name: "Mock 2"},
		},
	}, nil
}

func main() {
	lis, err := net.Listen("tcp", ":50051")
	if err != nil {
		log.Fatalf("failed to listen: %v", err)
	}
	s := grpc.NewServer()
	pb.Register{service_pascal}ServiceServer(s, &server{})
	reflection.Register(s)
	log.Printf("{service_pascal}Service listening on %v", lis.Addr())
	if err := s.Serve(lis); err != nil {
		log.Fatalf("failed to serve: %v", err)
	}
}
