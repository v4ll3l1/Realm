use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};
use serde::Serialize;
use sqlx::postgres::PgPoolOptions;
use std::env;

#[derive(Serialize)]
struct Status {
    status: String,
    version: String,
}

// 1. Health Check Route (Wichtig für Deployments)
#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(Status {
        status: "Realm is running 🚀".to_string(),
        version: "0.1.0".to_string(),
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Logger aktivieren (damit du siehst was passiert)
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // DB Connection laden (aus .env oder Environment)
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL muss gesetzt sein!");

    // Connection Pool erstellen
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Konnte nicht zur DB verbinden");

    println!("🌍 Realm Server läuft auf http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone())) // DB Pool an alle Routes geben
            .service(health_check)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
