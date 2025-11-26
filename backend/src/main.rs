mod routes;
use actix_web::{App, HttpServer, web};
use db::Db;
use anyhow::{Ok, Result};
use crate::routes::user;


#[actix_web::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv().unwrap();
    let db = Db::new().await.unwrap();
    HttpServer::new(move || {
        App::new()
            .service(
                web::scope("/user")
                    .service(user::create_user)
                    .service(user::signin)
                )
            .app_data(web::Data::new(db.clone()))
    }).bind("0.0.0.0:3000")
    .unwrap()
    .run()
    .await
    .unwrap();

    Ok(())
}
