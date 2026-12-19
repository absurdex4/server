use axum::{
    extract::{DefaultBodyLimit, Multipart},
    routing::{post},
    Router,
};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    std::fs::create_dir_all("uploads").unwrap();

    let serve_files = Router::new().nest_service("/files", ServeDir::new("uploads"));
    let upload_route = Router::new().route("/upload", post(upload_handler));

    let app = Router::new()
        .merge(upload_route)
        .merge(serve_files)
        .layer(DefaultBodyLimit::max(100 * 2048 * 2048));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    println!("Server running on port 3000");

    axum::serve(listener, app).await.unwrap();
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
