use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, to_document, Document}, options::ClientOptions, Client, Database
};
use serde_json::Value;
use tracing::error;

use crate::error::Error;

const TARGET_MONGO: &str = "DB-Mongo";

pub struct MongoDB {
    db: Database,
}

impl MongoDB {
    pub async fn new(uri: &str) -> Result<Self, Error> {
        let client_options = ClientOptions::parse(uri).await.map_err(|e| {
            let e = format!("Can not create Mongo ClientOptions instance: {:?}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })?;

        let mongo_client = Client::with_options(client_options).map_err(|e| {
            let e = format!("Can not create Mongo Client instance: {:?}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })?;

        let db = mongo_client.database("Subjects");
        mongo_client.list_database_names().await.map_err(|e| {
            let e = format!("Can not connect with Mongo server: {:?}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })?;

        Ok(Self {
            db,
        })
    }

    pub async fn post_value(&self, data: Value, subject_id: &str) -> Result<(), Error> {
        let collection = self.db.collection::<Document>(subject_id);

        // Si `lots` es un arreglo, iteramos sobre sus elementos,
        // de lo contrario, lo tratamos como un único objeto.
        let doc = to_document(&data).map_err(|e| {
            let e = format!("Can not convert JSON a BSON Document: {}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })?;

        // Insertamos los documentos en la colección.
        collection.insert_one(doc).await.map_err(|e| {
            let e = format!("Cant not insert document in MongoDB: {}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })?;

        Ok(())
    }

    pub async fn get_value(&self, subject_id: &str) -> Result<Vec<Value>, Error> {
        // Trabajamos con la colección "lots" usando Document para ser dinámicos
        let collection = self.db.collection::<Document>(subject_id);
        // Pasamos un filtro vacío para obtener todos los documentos
        let mut cursor = collection.find(doc! {}).await.map_err(|e| {
            let e = format!("Can not find lots: {}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })?;

        let mut docs = Vec::new();
        // Iteramos todos los documentos
        while let Some(doc) = cursor.try_next().await.map_err(|e| {
            let e = format!("Can not iterate into documents {}", e);
            error!(TARGET_MONGO, e);
            Error::Db(e)
        })? {
            // Convertimos cada documento a un JSON dinámico
            let json_value = serde_json::to_value(doc).map_err(|e| {
                let e = format!("Can not convert document into Value: {}", e);
                error!(TARGET_MONGO, e);
                Error::Db(e)
            })?;
            docs.push(json_value);
        }
        Ok(docs)
    }
}
