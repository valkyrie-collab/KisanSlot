#[derive(serde::Serialize, serde::Deserialize)]
pub struct Claims {
  sub: String,
  role: String,
  exp: u64
}

impl Claims {
  pub fn new(username: String, usr_role: String, expiration: u64 ) -> Claims {
    Claims { sub: username, role: usr_role, exp: expiration }
  }
  
  pub fn get_sub(&self) -> &str {
    &self.sub
  }
  
  pub fn get_role(&self) -> String {
    self.role.to_ascii_uppercase()
  }
  
  pub fn get_exp(&self) -> u64 {
    u64::clone(&self.exp)
  }
}