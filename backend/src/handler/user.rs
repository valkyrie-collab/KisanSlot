use std::env;
use std::io::Write;

use actix_web::{HttpResponse, get, post, web};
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
  let fmr_url: String = format!("{}/authorization/farmer-sign-up", url);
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
  let crd_url: String = format!("{}/authorization/co-ordinator-sign-up", url);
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
  let crd_url: String = format!("{}/authorization/sub-admin-sign-up", url);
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
  let crd_url: String = format!("{}/authentication/farmer-sign-in", url);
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
  let crd_url: String = format!("{}/authentication/co-ordinator-sign-in", url);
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
  let crd_url: String = format!("{}/authentication/sub-admin-sign-in", url);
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
  let crd_url: String = format!("{}/authentication/admin-sign-in", url);
  let response: Result<Response, reqwest::Error> = client.post(crd_url).header("content-type", "application/json").json(&payload).send().await;

  match response {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let status_code: u16 = xrs.status().as_u16();
      let msg: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": format!("unknown, status code {}", status_code)}));
      if is_success { HttpResponse::Ok() } else { HttpResponse::BadGateway() }.json(msg)
    }
    Err(xer) => {
      HttpResponse::BadGateway().body(format!("Response error, did not get response, exited with {}", xer))
    }
  } 
}

#[get("/sub-admin-acc-show/{usr_id}")]
pub async fn show_sub_admin(client: web::Data<Client>, usr_id: web::Path<String>) -> HttpResponse {
  let url: String = match env::var("SAM") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("sub admin sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let usr_id: String = usr_id.into_inner();
  let crd_url: String = format!("{}/show/sub-admin-acc-show/{}", url, usr_id); 
  let result: Result<Response, reqwest::Error> = client.get(crd_url).send().await;

  match result {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let json_data: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown error"}));

      if is_success { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(json_data)
    }
    Err(xer) => {
      log_writeln!(format!("[SUBADMIN] did not get any response from the client side, exited with error {}", xer));
      HttpResponse::BadRequest().json(serde_json::json!({"error": format!("[SUBADMIN] did not get any response from the client side, exited with error {}", xer)}))
    }
  }
}

#[get("/admin-acc-show/{usr_id}")]
pub async fn show_admin(client: web::Data<Client>, usr_id: web::Path<String>) -> HttpResponse {
  let url: String = match env::var("ADM") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("admin sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let usr_id: String = usr_id.into_inner();
  let crd_url: String = format!("{}/show/admin-acc-show/{}", url, usr_id);
  let result: Result<Response, reqwest::Error> = client.get(crd_url).send().await;

  match result {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let json_data: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown error"}));

      if is_success { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(json_data)
    }
    Err(xer) => {
      log_writeln!(format!("[ADMIN] did not get any response from the client side, exited with error {}", xer));
      HttpResponse::BadRequest().json(serde_json::json!({"error": format!("[ADMIN] did not get any response from the client side, exited with error {}", xer)}))
    }
  }
}

#[get("/farmer-acc-show/{usr_id}")]
pub async fn show_farmer(client: web::Data<Client>, usr_id: web::Path<String>) -> HttpResponse {
  let url: String = match env::var("FMR") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("farmer sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let usr_id: String = usr_id.into_inner();
  let crd_url: String = format!("{}/show/farmer-acc-show/{}", url, usr_id);
  let result: Result<Response, reqwest::Error> = client.get(crd_url).send().await;

  match result {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let json_data: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown error"}));

      if is_success { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(json_data)
    }
    Err(xer) => {
      log_writeln!(format!("[FARMER] did not get any response from the client side, exited with error {}", xer));
      HttpResponse::BadRequest().json(serde_json::json!({"error": format!("[FARMER] did not get any response from the client side, exited with error {}", xer)}))
    }
  }
}

#[get("/coordinator-acc-show/{usr_id}")]
pub async fn show_coordinator(client: web::Data<Client>, usr_id: web::Path<String>) -> HttpResponse {
  let url: String = match env::var("CRD") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("co-ordinator sign up enviroment error, exited with error {}", xer));

      return HttpResponse::InternalServerError().body("Did not get url data from .env");
    }
  };
  let usr_id: String = usr_id.into_inner();
  let crd_url: String = format!("{}/show/coordinator-acc-show/{}", url, usr_id);
  let result: Result<Response, reqwest::Error> = client.get(crd_url).send().await;

  match result {
    Ok(xrs) => {
      let is_success: bool = xrs.status().is_success();
      let json_data: serde_json::Value = xrs.json().await.unwrap_or(serde_json::json!({"error": "unknown error"}));

      if is_success { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(json_data)
    }
    Err(xer) => {
      log_writeln!(format!("[CO-ORDINATOR] did not get any response from the client side, exited with error {}", xer));
      HttpResponse::BadRequest().json(serde_json::json!({"error": format!("[CO-ORDINATOR] did not get any response from the client side, exited with error {}", xer)}))
    }
  }
}

#[get("/")]
pub async fn hello_website() -> HttpResponse { HttpResponse::Ok().body("Hello Website")}

pub async fn check_usr(sub: &str, role: &str) -> bool {
  let client: reqwest::Client = reqwest::Client::new();
  let url: String;
  let env_data: &str;
  
  match role {
    "ADMIN" => {
      env_data = "ADM";
      url = format!("/authentication/check_usr/{}/{}", role, sub);
    },
    "SUBADMIN" => {
      env_data = "SAM";
      url = format!("/authentication/check_usr/{}/{}", role, sub);
    },
    "COORDINATOR" => {
      env_data = "CRD";
      url = format!("/authentication/check_usr/{}", sub);
    },
    "FARMER" => {
      env_data = "FMR";
      url = format!("/authentication/check_usr/{}", sub);
    },
    _ => {
      log_writeln!(format!("[AUTH] Role '{}' is not a valid role", role));
      return false;
    }
  }

  let env_string: String = match env::var(env_data) {
    Ok(xes) => xes,
    Err(xer) => {
      log_writeln!(format!("Env cannot read {} check if there, exited with error {}", env_data, xer));
      return false;
    }
  };
  let fnl_url: String = format!("{}{}", env_string, url);
  let response: Result<reqwest::Response, reqwest::Error> = client.get(fnl_url).send().await;
  
  match response {
    Ok(xrp) => {
      let is_success: bool = xrp.status().is_success();
      
      if !is_success {
        log_writeln!(format!("Response is not a success for ID: {}, exited with status code {}", sub, xrp.status().as_u16()));
        return false;
      }
      
      let msg: bool = xrp.text().await.unwrap_or(String::from("false")).parse().unwrap_or(false);
      
      msg
    },
    Err(xer) => {
      log_writeln!(format!("[AUTH] Did not get any response, exited with error {}", xer));
      false
    }
  }
}