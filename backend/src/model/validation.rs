pub enum ValidationResponseType {
  Ok, BadRequest, InternalServerError, FileNotFound, QueryError, 
}

impl ValidationResponseType {
  pub fn into_string(&self) -> Option<&str> {
    match self {
      ValidationResponseType::Ok => Some("Ok"),
      ValidationResponseType::FileNotFound => Some("FileNotFound"),
      ValidationResponseType::QueryError => Some("QueryError"),
      ValidationResponseType::InternalServerError => Some("InternalServerError"),
      _ => None
    }
  }
}

pub struct ValidationOutcome {
  valid: bool,
  resp_typ: ValidationResponseType,
  message: String
}

impl ValidationOutcome {
  pub fn new(val: bool, msg: String, val_out: ValidationResponseType) -> ValidationOutcome {
    ValidationOutcome { valid: val, message: msg, resp_typ: val_out }
  }
  
  pub fn is_valid(&self) -> bool {
    bool::clone(&self.valid)
  }
  
  pub fn get_message(&self) -> &str {
    &self.message
  }
  
  pub fn get_validation(&self) -> Option<&str> {
    self.resp_typ.into_string()
  }
}