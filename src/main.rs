use actix_files::Files;
use actix_web::{web, App, HttpServer, HttpResponse, Responder, get};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use actix_files::NamedFile;
use std::path::PathBuf;

#[get("/")]
async fn index() -> actix_web::Result<NamedFile> {
    Ok(NamedFile::open("static/index.html")?)
}
// Shared game state to store the secret number
#[derive(Debug)]
struct GameState {
    secret_number: u32,
}

// Structure to accept guess from frontend
#[derive(Deserialize)]
struct GuessRequest {
    guess: u32,
}

// Structure to send response back to frontend
#[derive(Serialize)]
struct GuessResponse {
    feedback: String,
}

// POST /guess - Check the guess and return feedback
async fn guess(
    data: web::Data<Arc<Mutex<GameState>>>,
    json: web::Json<GuessRequest>,
) -> impl Responder {
    let state = data.lock().unwrap();
    let feedback = if json.guess < state.secret_number {
        "Too low!".to_string()
    } else if json.guess > state.secret_number {
        "Too high!".to_string()
    } else {
        "🎉 Correct! You guessed it!".to_string()
    };

    HttpResponse::Ok().json(GuessResponse { feedback })
}

// POST /restart - Generate a new secret number
async fn restart(data: web::Data<Arc<Mutex<GameState>>>) -> impl Responder {
    let mut state = data.lock().unwrap();
    state.secret_number = rand::thread_rng().gen_range(1..=100);
    HttpResponse::Ok().body("Game restarted.")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = Arc::new(Mutex::new(GameState {
        secret_number: rand::rngs::ThreadRng::default().gen_range(1..=100),
    }));

    println!("🚀 Server running at: http://localhost:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .route("/guess", web::post().to(guess))
            .route("/restart", web::post().to(restart))
            .service(Files::new("/", "./static").index_file("index.html")) // Serve static files
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

