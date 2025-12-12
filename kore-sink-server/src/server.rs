//! Kore Sink Server
//! 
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
//! 

use tonic::{transport::Server, Request, Response, Status};
use sink::{sink_service_server::{SinkService, SinkServiceServer}, Event, Subject};
use tokio_stream::wrappers::ReceiverStream;

pub mod sink {
  tonic::include_proto!("sink");
}

#[derive(Debug, Default)]
pub struct Service {}

#[tonic::async_trait]
impl SinkService for Service {

  type GetSubjectEventsStream = ReceiverStream<Result<Event, Status>>;

  async fn get_subject_events(
    &self,
    request: Request<Subject>,
  ) -> Result<Response<Self::GetSubjectEventsStream>, Status> {
    println!("Got a request: {:?}", request);

    let (tx, rx) = tokio::sync::mpsc::channel(4);

    let subject = request.into_inner();
    let _subject_id = subject.id;
    let _from = subject.from;
    let _to = subject.to;

    tokio::spawn(async move {
      for i in 0..10 {
      }
    });

    Ok(Response::new(ReceiverStream::new(rx)))
  }

} 
/* 
pub async fn start_server(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
  let addr = addr.parse()?;
  let service = Service::default();

  println!("Server listening on {}", addr);

  Server::builder()
    .add_service(SinkServiceServer::new(service))
    .serve(addr)
    .await?;

  Ok(())
}
*/

pub struct SubjectIterator {
  subject: Subject,
}