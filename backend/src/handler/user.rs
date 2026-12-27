use std::env;
use std::io::Write;

use actix_web::{HttpResponse, web, post};
use reqwest::{Client, Response};
use crate::{log_writeln, model::user};

//Sign Up
#[post("/farmer-sign-up")]
pub async fn fmr_sign_up(client: web::Data<Client>, payload: web::Json<user::Farmer>) -> HttpResponse {
  let url: String = match env::var("FMR") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("farmer sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let fmr_url: String = format!("{}/farmer-sign-up", url);
  let response: Result<Response, reqwest::Error> = client.post(fmr_url).header("content-type", "application/json").json(&payload).send().await;
  
  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  }
}

#[post("/co-ordinator-sign-up")]
pub async fn cord_sign_up(client: web::Data<Client>, payload: web::Json<user::Coordinator>) -> HttpResponse {
  let url: String = match env::var("CRD") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("co-ordinator sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let crd_url: String = format!("{}/co-ordinator-sign-up", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)     
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  }
}

#[post("/sub-admin-sign-up")]
pub async fn sam_sign_up(client: web::Data<Client>, payload: web::Json<user::SubAdmin>) -> HttpResponse {
  let url: String = match env::var("SAM") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("sub admin sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let crd_url: String = format!("{}/sub-admin-sign-up", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)     
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  }
}

//Sign In
#[post("/farmer-sign-in")]
pub async fn fmr_sign_in(client: web::Data<Client>, payload: web::Json<user::UsrSignIn>) -> HttpResponse {
  let url: String = match env::var("FMR") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("Farmer sign in enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let crd_url: String = format!("{}/farmer-sign-up", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)     
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  }
}

#[post("/co-ordinator-sign-in")]
pub async fn cord_sign_in(client: web::Data<Client>, payload: web::Json<user::UsrSignIn>) -> HttpResponse {
  let url: String = match env::var("CRD") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("co-ordinator sign in enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let crd_url: String = format!("{}/co-ordinator-sign-in", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  }
}

#[post("/sub-admin-sign-in")]
pub async fn sam_sign_in(client: web::Data<Client>, payload: web::Json<user::UsrSignIn>) -> HttpResponse {
  let url: String = match env::var("SAM") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("sub admin sign in enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let crd_url: String = format!("{}/sub-admin-sign-in", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)     
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  }
}

#[post("/admin-sign-in")]
pub async fn adm_sign_in(client: web::Data<Client>, payload: web::Json<user::UsrSignIn>) -> HttpResponse {
  let url: String = match env::var("ADM") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("sub admin sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let crd_url: String = format!("{}/admin-sign-in", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown"}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  } 
}