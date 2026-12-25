use actix_web::{HttpResponse, web, post};
use kisanslot::model::{database::Database, user};

//sign up
#[post("/farmer-sign-up")]
pub async fn fmr_sign_up(db: web::Data<Database>, usr_farmer: web::Json<user::Farmer>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/co-ordinator-sign-up")]
pub async fn cord_sign_up(db: web::Data<Database>, usr_farmer: web::Json<user::Coordinator>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/sub-admin-sign-up")]
pub async fn sam_sign_up(db: web::Data<Database>, usr_farmer: web::Json<user::SubAdmin>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

//sign in
#[post("/farmer-sign-in")]
pub async fn fmr_sign_in(db: web::Data<Database>, usr_farmer: web::Json<user::Farmer>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/co-ordinator-sign-in")]
pub async fn cord_sign_in(db: web::Data<Database>, usr_farmer: web::Json<user::Coordinator>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/sub-admin-sign-in")]
pub async fn sam_sign_in(db: web::Data<Database>, usr_farmer: web::Json<user::SubAdmin>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}

#[post("/admin-sign-in")]
pub async fn adm_sign_in(db: web::Data<Database>, usr_farmer: web::Json<user::Admin>) -> HttpResponse {
  HttpResponse::Ok().body("body")
}