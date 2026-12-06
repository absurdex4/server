use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
	let app = Router::new().route("/", get(|| async { "F¥ck boys && math&comp_sci teachers. I did it with my hands~~~" }));  
	
	let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
	println!("localhost:3000...");

	axum::serve(listener, app).await.unwrap();
}
