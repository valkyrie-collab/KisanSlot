use std::io::Write;
use std::env;
use actix_web::{HttpMessage, body::MessageBody, dev::{ServiceRequest, ServiceResponse}, middleware::Next, web};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode};
use reqwest::{Client, Response};

use crate::{log_writeln, model::claims::Claims};

pub async fn generate_token(sub: &str, role: &str) -> Option<String> {
  let key: String = match env::var("SECRET_KEY") {
    Ok(xsk) => xsk,
    Err(xer) => {
      log_writeln!(format!("Did not find secret key, exited with {}", xer));
      return None;
    }
  };
  let usr: String = String::from(sub);
  let role: String = String::from(role);
  let exp: u64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
    Ok(xstd) => xstd.as_secs() + (7 * 24 * 3600),
    Err(xer) => {
      log_writeln!(format!("Did not find secret key, exited with {}", xer));
      return None;
    }
  };
  let claims: Claims = Claims::new(usr, role, exp);
  let encoding_key: EncodingKey = match EncodingKey::from_secret(key.as_bytes()) {
    Ok(xek) => xek,
    Err(xer) => {
      log_writeln!(format!("Did not find secret key, exited with {}", xer));
      return None
    }
  };
  let encode: Result<String, jsonwebtoken::errors::Error> = encode(&Header::default(), &claims, &encoding_key);

  match encode {
    Ok(xec) => Some(xec),
    Err(xer) => {
      log_writeln!(format!("Did not find secret key, exited with {}", xer));
      return None
    }
  }
}

pub async fn validate_token(req: ServiceRequest, auth: BearerAuth) -> Result<ServiceRequest, (actix_web::Error, ServiceRequest)> {
  let client: &web::Data<Client> = if let Some(xrq) = req.app_data() { xrq } else { 
    let atc_err: actix_web::Error = actix_web::error::ErrorExpectationFailed("There no Client Data");
    return Err((atc_err, req));
  };
  let key: String = match env::var("SECRET_KEY") {
    Ok(xsk) => xsk,
    Err(xer) => {
      log_writeln!(format!("Did not find secret key, exited with {}", xer));
      let atc_err: actix_web::Error = actix_web::error::ErrorExpectationFailed("There no Secret Key");
      return Err((atc_err, req));
    }
  };
  let decode_key: DecodingKey = match DecodingKey::from_secret(key.as_bytes()) {
    Ok(xdk) => xdk,
    Err(xer) => {
      log_writeln!(format!("Cannot Decode the key, exited with error {}", xer));
      let atc_err: actix_web::Error = actix_web::error::ErrorExpectationFailed("Cannot Decode Key");
      return Err((atc_err, req));
    }
  };
  let decode: Result<TokenData<Claims>, jsonwebtoken::errors::Error> = decode(auth.token(), &decode_key, &Validation::default());
  
  match decode {
    Ok(xdc) => {
      let claim: Claims = xdc.claims;
      let response: Result<Response, reqwest::Error> = client.get("http://localhost:8080/user/check_usr").send().await;
      
      match response {
        Ok(xrs) => {
          let is_success: bool = xrs.status().is_success();
          let bool_resp: bool = xrs.text().await.unwrap_or(String::from("false")).parse().unwrap_or(false);
          
          if bool_resp && is_success {
            req.extensions_mut().insert(claim);
            Ok(req)
          } else {
            let atc_err: actix_web::Error = actix_web::error::ErrorExpectationFailed("Either Success bool_response is not correct");
            return Err((atc_err, req));
          }
        },
        Err(xer) => {
          log_writeln!(format!("Did not get any response, exited with error {}", xer));
          let atc_err: actix_web::Error = actix_web::error::ErrorExpectationFailed("Did not get any response");
          Err((atc_err, req))
        }
      }
      
    },
    Err(xer) => {
      log_writeln!(format!("Cannot decond to get the token data, exited with error {}", xer));
      let atc_err: actix_web::Error = actix_web::error::ErrorExpectationFailed("Cannot Decode Key to get token data");
      return Err((atc_err, req));
    }
  }
}

//check if admin
pub async fn required_admin(req: ServiceRequest, next: Next<impl MessageBody>) -> Result<ServiceResponse<impl MessageBody>, actix_web::Error> {
  let is_admin: bool = req.extensions().get::<Claims>().map(|xcl| xcl.get_role() == "admin").unwrap_or(false);

  if !is_admin {
    log_writeln!(format!("Is not admin"));

    let err: actix_web::Error = actix_web::error::ErrorInternalServerError("Is not admin");
    
    return Err(err);
  }
  
  next.call(req).await
}