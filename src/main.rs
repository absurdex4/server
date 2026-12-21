use axum::{
	extract::{DefaultBodyLimit, Multipart},
	routing::{get, post},
	Router,
	response::Html
};

use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    std::fs::create_dir_all("uploads").unwrap();

    let serve_files = Router::new().nest_service("/files", ServeDir::new("uploads"));
    let upload_route = Router::new().route("/upload", post(upload_handler));

    let app = Router::new()
	.route("/", get(index_handler))
	.route("/api/files", get(list_files_handler))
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

async fn index_handler() -> Html<&'static str> {
	Html(r#"<!doctype html>
<meta charset="utf-8">
<title>Server</title>
<h1>Files on server</h1>
<pre id="out">Loading...</pre>
<script>
fetch('/api/files')
	.then(r => r.text())
	.then(t => document.getElementById('out').textContent = t)
	.catch(e = > document.getElementById('out').textContent = 'Error: ' + e);
</script>"#)
}

async fn list_files_handler() -> Result<String, (axum::http::StatusCode, String)> {
	let entries = std::fs::read_dir("uploads")
		.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
	
	let mut names = Vec::new();
	for entry in entries {
		let entry = entry
			.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
		if let Some(name) = entry.file_name().to_str() {
			names.push(name.to_string());
		}
	}

	if names.is_empty() {
		Ok("Storage is empty~".to_string())
	} else {
		Ok(names.join("\n"))
	}
} 

