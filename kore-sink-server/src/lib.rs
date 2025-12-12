//! Kore Sink Server
//! 
//! This library provides server functionality for handling requests from
//! Kore Sink clients.
//! This module provides the server implementation for the Kore Sink service.
//! It handles incoming requests from clients and processes them accordingly.
//! 
//! This module defines the gRPC server and the service implementation.
//! It uses Tonic for gRPC functionality and Prost for protocol buffer support.
//! The server listens for incoming requests and routes them to the appropriate
//! service methods.
//! It is designed to be efficient and scalable, handling multiple requests concurrently.
//! The server is built using the Tokio runtime, allowing for asynchronous processing of requests.
//! It also includes error handling to manage potential issues during request processing.

pub mod server;

pub mod sink {
  tonic::include_proto!("sink");
}

pub use sink::{
    Event, Subject,
    sink_service_server::{SinkService, SinkServiceServer},
};

pub use tonic::{transport::Server, Request, Response, Status};