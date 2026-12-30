use std::io::Write;

use actix_web::{HttpResponse, get, post, web};
use bcrypt::verify;
use kisanslot::{auth::generate_token, log_writeln, model::{database::UsrDatabase, user::{self, DisplayFarmer}, validation}};
use sqlx::{Postgres, QueryBuilder, postgres::PgQueryResult};

async fn res_fmr_sign_in(db: &web::Data<UsrDatabase>, usr_farmer: &user::UsrSignIn) -> Option<String> {
  let gen_query: String = if let Some(xgq) = user::Usr::FARMER.gen_query(
    "SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )"
  ) { xgq } else {
    log_writeln!(String::from("[FARMER] Cannot generate farmer check query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_farmer.get_id()).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xqr)) => {
      if !xqr { 
        log_writeln!(format!("[FARMER] farmer of ID: {} do not exist", usr_farmer.get_id()));
        return None; 
      }
      
      let gen_query: String = if let Some(xgq) = user::Usr::FARMER.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_farmer.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { 
            log_writeln!(format!("[FARMER] Password is empty, of id {}", usr_farmer.get_id())); 
            return None; 
          }
          
          match verify(usr_farmer.get_password(), &xpqr) { 
            Ok(xbl) => { 
              if !xbl {
                log_writeln!(format!("[FARMER] password of id {} did not match", usr_farmer.get_id()));
                return None;
              }
            },
            Err(xer) => {
              log_writeln!(format!("[FARMER] password verification error, exited with error {}", xer));
              return None; 
            }
          }         
          
          generate_token(usr_farmer.get_id(), usr_farmer.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("[FARMER] Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("[FARMER] Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("[FARMER] Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("[FARMER] Query Did not ran, exited with error {}", xer));
      None
    }
  }
}


async fn res_fmr_sign_up(db: &web::Data<UsrDatabase>, usr_farmer: &user::Farmer) -> validation::ValidationOutcome {
  let gen_query: String = if let Some(xstr) = user::Usr::FARMER.gen_query(
    "INSERT INTO $t (id, password, name, address, latitude, longitude, phone_num, role) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"
  ) { xstr } else { 
    let msg: String = String::from("Cannot generate farmer query");
    return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::InternalServerError); 
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let fmr_pass: &str = if let Some(xfp) = usr_farmer.get_password() { xfp } else {
    let msg: String = String::from("Framer password cannot be null");
    return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::BadRequest);
  };
  let pass: String = match bcrypt::hash(fmr_pass, bcrypt::DEFAULT_COST) {
    Ok(xps) => xps,
    Err(xer) => {
      let msg: String = format!("Error while hashing, exited with error {}", xer);
      return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::InternalServerError);
    }
  };
  let query_result: Result<PgQueryResult, sqlx::Error> = query.build().bind(usr_farmer.get_id()).bind(pass).bind(usr_farmer.get_name())
    .bind(usr_farmer.get_address()).bind(usr_farmer.get_latiduted_longitude().0).bind(usr_farmer.get_latiduted_longitude().1)
    .bind(usr_farmer.get_phone_number()).bind(usr_farmer.get_role()).execute(db.get_database()).await;
  
  match query_result {
    Ok(xqr) => {
      let rows_affected: u64 = xqr.rows_affected();
      let msg: String;
      
      if rows_affected > 0 {
        msg = format!("Query Successful, rows affected {}", rows_affected);
        validation::ValidationOutcome::new(true, msg, validation::ValidationResponseType::Ok)
      } else {
        msg = String::from("Query Successful, but rows did not affected, affected rows zero");
        validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::QueryError)
      }
    }
    Err(xer) => {
      let msg: String = format!("Query Unsuccessful, rows affected zero, exited with error {}", xer);
      validation::ValidationOutcome::new(true, msg, validation::ValidationResponseType::InternalServerError)
    }
  }
}

async fn res_check_usr(db: &web::Data<UsrDatabase>, usr_id: &str) -> bool {
  let gen_query: Option<String> = user::Usr::FARMER.gen_query("SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )");
  let gen_query_is: String = if let Some(xqr) = gen_query { xqr } else {
    log_writeln!(String::from("[CHECK USR] query is not generated"));
    return false;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query_is);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_id).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xbl)) => xbl,
    Ok(None) => {
      log_writeln!(format!("[CHECK USR] query did not return boolean value"));
      false
    }
    Err(xer) => {
      log_writeln!(format!("[CHECK USR] query did not run, exited with error {}", xer));
      false
    }
  }
}

async fn res_show_farmer(db: &web::Data<UsrDatabase>, usr_id: &str) -> Option<DisplayFarmer> {
  let gen_query: String = if let Some(xur) = user::Usr::FARMER.gen_query(
    "SELECT id, name, address, latitude, longitude, phone_num, role FROM $t WHERE id = $1") {
    xur
  } else {
    log_writeln!(format!("[FARMER] cannot generate farmer query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<DisplayFarmer>, sqlx::Error> = query.build_query_as().bind(usr_id).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(xqr) => xqr,
    Err(xer) => {
      log_writeln!(format!("[FARMER] query did not ran, exited with error {}", xer));
      None
    }
  }
}

#[post("/farmer-sign-in")]
pub async fn fmr_sign_in(db: web::Data<UsrDatabase>, usr_farmer: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_farmer.into_inner();
  let result: Option<String> = res_fmr_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ 
    "usr_id": usr.get_id(),
    "token": result 
  }))
}

#[post("/farmer-sign-up")]
pub async fn fmr_sign_up(db: web::Data<UsrDatabase>, usr_farmer: web::Json<user::Farmer>) -> HttpResponse {
  let mut usr: user::Farmer = usr_farmer.into_inner();

  if usr.get_id().is_none() {
    let uuid: String = uuid::Uuid::new_v4().to_string();
    if let Err(xer) = usr.set_id(&format!("FMR-{}", uuid)) {
      log_writeln!(format!("[FARMER] cannot set farmer Id exited with error, {}", xer));
      return HttpResponse::InternalServerError().body("Farmer sign up, Id setup error ");
    };
  }

  let result: validation::ValidationOutcome = res_fmr_sign_up(&db, &usr).await;

  if result.is_valid() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({
    "usr_id": usr.get_id(),
    "message": result.get_message(),
    "response_type": result.get_validation()
  }))
}

#[get("/check_usr/{usr_id}")]
pub async fn check_usr(db: web::Data<UsrDatabase>, usr_params: web::Path<String>) -> HttpResponse {
  let usr: String = usr_params.into_inner();
  let boolean_result: bool = res_check_usr(&db, &usr).await;

  HttpResponse::Accepted().body(boolean_result.to_string())
}

#[get("/farmer-acc-show/{usr_id}")]
pub async fn show_farmer(db: web::Data<UsrDatabase>, usr_id: web::Path<String>) -> HttpResponse {
  let usr_id: String = usr_id.into_inner();
  let result: Option<DisplayFarmer> = res_show_farmer(&db, &usr_id).await;

  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(result)
}