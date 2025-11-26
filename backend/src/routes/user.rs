use std::env;

use actix_web::{HttpResponse, post, web::{self, Json}};
use db::{Db, models::user::CreateUserResponse};
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use anyhow::Result;


#[derive(Serialize,Deserialize,Debug)]
struct CreateUserBody {
    pub username: String,
    pub password: String
}

#[derive(Serialize, Deserialize)]
struct TokenValues {
    sub : String,
    exp : usize
}

#[derive(Serialize, Deserialize)]
struct SigninResponse { 
    token : String
}

impl TokenValues {
    pub fn new(sub: String) -> Self {
        Self{
            sub,
            exp:100000000000000
        }
    }
}

#[post("/create")]
pub async fn create_user(db:web::Data<Db>,data:Json<CreateUserBody>) -> Result<Json<CreateUserResponse>, actix_web::error::Error>{
    let user = db.create_user(&data.username, &data.password).await
        .map_err(|e| actix_web::error::ErrorConflict(e.to_string()))?;

    Ok(Json(CreateUserResponse {
        id: user.id
    }))
}


#[post("/signin")]
pub async fn signin(db:web::Data<Db>,data:Json<CreateUserBody>) -> Result<Json<SigninResponse>, actix_web::error::Error> {
    let user = db.get_user_by_username(&data.username).await.unwrap();

    if user.password != data.password {
        HttpResponse::NoContent().json("Password Incorrect".to_string());
    }

    let token = encode(
        &Header::default(), 
        &TokenValues::new(user.id), 
        &EncodingKey::from_secret(
            env::var("SECRET_KEY")
                .map_err(|e| actix_web::error::ErrorInternalServerError(e.to_string()))?.as_bytes())
        )
        .map_err(|e| actix_web::error::ErrorInternalServerError(e.to_string()))?;


        Ok(Json(SigninResponse { token }))

}