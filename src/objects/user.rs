use serde::{Deserialize, Serialize};
#[derive(Serialize)]
pub struct UserResponse {
    pub user_id: u32,
    pub user_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInput {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct UserOutput {
    pub id: i32,
    pub username: String,
    pub email: String,
}
