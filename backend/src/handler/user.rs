use actix_web::{HttpResponse, web, post};
use reqwest::Client;
use crate::model::user;

//Sign Up
#[post("/farmer-sign-up")]
pub async fn fmr_sign_up(client: web::Data<Client>, payload: web::Json<user::Farmer>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/co-ordinator-sign-up")]
pub async fn cord_sign_up(client: web::Data<Client>, payload: web::Json<user::Coordinator>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/sub-admin-sign-up")]
pub async fn sam_sign_up(client: web::Data<Client>, payload: web::Json<user::SubAdmin>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

//Sign In
#[post("/farmer-sign-in")]
pub async fn fmr_sign_in(client: web::Data<Client>, payload: web::Json<user::Farmer>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/co-ordinator-sign-in")]
pub async fn cord_sign_in(client: web::Data<Client>, payload: web::Json<user::Coordinator>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/sub-admin-sign-in")]
pub async fn sam_sign_in(client: web::Data<Client>, payload: web::Json<user::SubAdmin>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/admin-sign-in")]
pub async fn adm_sign_in(client: web::Data<Client>, payload: web::Json<user::Admin>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}