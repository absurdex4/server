use axum::{
        extract::{DefaultBodyLimit, Multipart},
        routing::{get, post},
        Router,
        response::Html,
        Json
};

use tower_http::services::ServeDir;

use serde::Serialize;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("uploads")?;

    let serve_files = Router::new().nest_service("/files", ServeDir::new("uploads"));
    let upload_route = Router::new().route("/upload", post(upload_handler));

    let app = Router::new()
        .route("/", get(index_handler))
        .route("/api/files", get(list_files_handler))
        .merge(upload_route)
        .merge(serve_files)
        .layer(DefaultBodyLimit::max(100 * 2048 * 2048));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server running on port 3000");

    axum::serve(listener, app).await?;
        Ok(())
}

#[derive(Serialize)]
struct FileEntry {
    name: String,
    url: String,
}

async fn upload_handler(mut multipart: Multipart) -> Result<String, String> {
    while let Some(field) = multipart.next_field().await.map_err(|e| e.to_string())? {
        if field.name() == Some("file") {
            let file_name = field.file_name().unwrap_or("upload.jpg").to_string();
            let data = field.bytes().await.map_err(|e| e.to_string())?;
            let path = format!("uploads/{}", file_name);
            std::fs::write(&path, data).map_err(|e| e.to_string())?;
            return Ok(format!("File saved: /files/{}", file_name));
        }
    }
    Err("Field file not found".to_string())
}

async fn index_handler() -> Html<&'static str> {
        Html(include_str!("../static/index.html"))
}

async fn list_files_handler() -> Result<Json<Vec<FileEntry>>, (axum::http::StatusCode, String)> {
        let entries = std::fs::read_dir("uploads")
                .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let mut files = Vec::new();

        for entry in entries {
                let entry = entry
                        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
                if let Some(name) = entry.file_name().to_str() {
                        files.push(FileEntry {
                            name: name.to_string(),
                            url: format!("/files/{}", name),
                        });
                }
        }

        Ok(Json(files))
}
