use serde::{Deserialize, Serialize};
#[derive(Debug, Deserialize)]
pub struct LoginInput {
    pub username: String,
    pub phone_number: String,
    pub verification_code: String,
}

#[derive(Debug, Serialize)]
pub struct LoginOutput {
    pub id: i32,
    pub username: String,
    pub email: String,
}
