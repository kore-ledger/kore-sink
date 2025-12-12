//! Kore Sink Client
//! 
//! This library provides client functionality for connecting to and interacting
//! with Kore Sink services.
//! 

use tonic::{transport::Server, Request, Response, Status};
use sink::{sink_service_client::SinkServiceClient, Subject, Event};

pub mod sink {
  tonic::include_proto!("sink");
}

#[derive(Debug)]
pub struct SinkClient {
  client: SinkServiceClient<tonic::transport::Channel>,
}

impl SinkClient {
  pub async fn connect<D>(dst: D) -> Result<Self, Box<dyn std::error::Error>>
  where
    D: std::convert::TryInto<tonic::transport::Endpoint>,
    D::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
  {
    let client = SinkServiceClient::connect(dst).await?;
    Ok(Self { client })
  }

  pub async fn get_subject_events(
    &mut self,
    subject: Subject,
  ) -> Result<tonic::Streaming<Event>, Box<dyn std::error::Error>> {
    let request = Request::new(subject);
    let response = self.client.get_subject_events(request).await?;
    Ok(response.into_inner())
  }
}