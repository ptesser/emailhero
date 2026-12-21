use std::time::Duration;

use oauth2::reqwest::{
    StatusCode,
    blocking::{Client, Response},
    header::CONTENT_TYPE,
};
use serde::Deserialize;
use serde_json::json;
use url::Url;

use super::{Embedder, SemanticError};

/// The Ollama of this computer. Texts never leave it: no proxy, no other address.
pub struct Ollama {
    client: Client,
    base: Url,
}

#[derive(Deserialize)]
struct Models {
    models: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    name: String,
}

#[derive(Deserialize)]
struct Embeddings {
    embeddings: Vec<Vec<f32>>,
}

impl Ollama {
    pub fn local() -> Self {
        Self::at(Url::parse("http://127.0.0.1:11434").expect("a valid address"))
    }

    fn at(base: Url) -> Self {
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(300))
            .build()
            .expect("a client without settings that can fail");
        Self { client, base }
    }

    /// Whether Ollama runs and has the model.
    pub fn check(&self, model: &str) -> Result<(), SemanticError> {
        let response = self.send(self.client.get(self.url("api/tags")))?;
        let models: Models = read(response)?;
        let tagged = |name: &str| name == model || name.strip_suffix(":latest") == Some(model);
        if models.models.iter().any(|found| tagged(&found.name)) {
            Ok(())
        } else {
            Err(SemanticError::MissingModel(model.into()))
        }
    }

    fn url(&self, path: &str) -> Url {
        self.base.join(path).expect("a relative path")
    }

    fn send(
        &self,
        request: oauth2::reqwest::blocking::RequestBuilder,
    ) -> Result<Response, SemanticError> {
        request.send().map_err(|error| {
            if error.is_connect() {
                SemanticError::NotRunning
            } else {
                SemanticError::Ollama(error.to_string())
            }
        })
    }
}

impl Embedder for Ollama {
    fn embed(&self, model: &str, texts: &[String]) -> Result<Vec<Vec<f32>>, SemanticError> {
        let body = json!({ "model": model, "input": texts, "truncate": true });
        let response = self.send(
            self.client
                .post(self.url("api/embed"))
                .header(CONTENT_TYPE, "application/json")
                .body(body.to_string()),
        )?;
        if response.status() == StatusCode::NOT_FOUND {
            return Err(SemanticError::MissingModel(model.into()));
        }
        let embeddings: Embeddings = read(response)?;
        if embeddings.embeddings.len() != texts.len() {
            return Err(SemanticError::Ollama("a vector is missing".into()));
        }
        Ok(embeddings.embeddings)
    }
}

fn read<T: serde::de::DeserializeOwned>(response: Response) -> Result<T, SemanticError> {
    let status = response.status();
    let text = response
        .text()
        .map_err(|error| SemanticError::Ollama(error.to_string()))?;
    if !status.is_success() {
        return Err(SemanticError::Ollama(format!("{status}: {text}")));
    }
    serde_json::from_str(&text).map_err(|error| SemanticError::Ollama(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::{Matcher, Server};

    fn ollama(server: &Server) -> Ollama {
        Ollama::at(Url::parse(&server.url()).unwrap())
    }

    #[test]
    fn finds_the_model_with_or_without_its_tag() {
        let mut server = Server::new();
        server
            .mock("GET", "/api/tags")
            .with_body(r#"{"models":[{"name":"bge-m3:latest"},{"name":"qwen3-embedding:4b"}]}"#)
            .expect(3)
            .create();
        let ollama = ollama(&server);

        ollama.check("bge-m3").unwrap();
        ollama.check("qwen3-embedding:4b").unwrap();
        let missing = ollama.check("qwen3-embedding:8b").unwrap_err();
        assert!(
            matches!(missing, SemanticError::MissingModel(_)),
            "{missing}"
        );
    }

    #[test]
    fn sends_the_texts_and_reads_their_vectors() {
        let mut server = Server::new();
        let mock = server
            .mock("POST", "/api/embed")
            .match_body(Matcher::Json(json!({
                "model": "bge-m3", "input": ["uno", "due"], "truncate": true
            })))
            .with_body(r#"{"embeddings":[[0.5,1.0],[1.0,0.0]]}"#)
            .create();

        let vectors = ollama(&server)
            .embed("bge-m3", &["uno".into(), "due".into()])
            .unwrap();

        mock.assert();
        assert_eq!(vectors, [[0.5, 1.0], [1.0, 0.0]]);
    }

    #[test]
    fn tells_a_missing_model_from_an_ollama_that_does_not_run() {
        let mut server = Server::new();
        server
            .mock("POST", "/api/embed")
            .with_status(404)
            .with_body(r#"{"error":"model \"bge-m3\" not found"}"#)
            .create();
        let missing = ollama(&server).embed("bge-m3", &["uno".into()]);
        assert!(matches!(missing, Err(SemanticError::MissingModel(_))));

        let closed = Ollama::at(Url::parse("http://127.0.0.1:9").unwrap()).check("bge-m3");
        assert!(
            matches!(closed, Err(SemanticError::NotRunning)),
            "{closed:?}"
        );
    }
}
