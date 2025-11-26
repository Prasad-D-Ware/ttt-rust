use serde::{Deserialize, Serialize};
use anyhow::{Ok, Result};
use sqlx::types::Uuid;

use crate::{Db};

#[derive(Serialize,Deserialize,Debug)]
pub struct User {
    pub id : String,
    pub username: String,
    pub password: String
}

#[derive(Serialize,Deserialize)]
pub struct CreateUserResponse  {
    pub id : String
}

impl Db {
    pub async fn create_user(&self,username: &String, password: &String)-> Result<CreateUserResponse> {

        // println!("{},{}",username,password);
        let u = sqlx::query_as!(CreateUserResponse, "INSERT INTO users (username, password) VALUES ($1, $2) RETURNING id", username, password)
        .fetch_one(&self.pool)
        .await?;

        Ok(CreateUserResponse { id: u.id })
    }

    pub async fn get_user_by_username(&self, username: &String) -> Result<User> {
        let u = sqlx::query_as!(User,"SELECT username, password, id FROM USERS where username=$1",username)
            .fetch_one(&self.pool)
            .await?;
        Ok(u)
    }

    pub async fn get_user_by_id(&self, id: Uuid) -> Result<User> {
        let u = sqlx::query_as!(User,"SELECT username, password, id FROM USERS where id=$1",id)
            .fetch_one(&self.pool)
            .await?;
        Ok(u)
    }
}