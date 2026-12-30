use std::io::Write;

use actix_web::{HttpResponse, get, post, web};
use bcrypt::verify;
use kisanslot::{auth::generate_token, log_writeln, model::{database::Database, user::{self, DisplayAdmin, DisplaySubAdmin}, validation}};
use sqlx::{Postgres, QueryBuilder, postgres::PgQueryResult};

//sign up true function
async fn res_sam_sign_up(db: &web::Data<Database>, usr_sub_admin: &user::SubAdmin) -> validation::ValidationOutcome {
  let gen_query: String = if let Some(xstr) = user::Usr::SUBADMIN.gen_query(
    "INSERT INTO $t (id, password, name, address, latitude, longitude, phone_num, role) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"
  ) { xstr } else { 
    let msg: String = String::from("Cannot generate sub-admin query");
    return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::InternalServerError);
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let sam_pass: &str = if let Some(xfp) = usr_sub_admin.get_password() { xfp } else {
    let msg: String = String::from("Framer password cannot be null");
    return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::BadRequest);
  };
  let pass: String = match bcrypt::hash(sam_pass, bcrypt::DEFAULT_COST) {
    Ok(xps) => xps,
    Err(xer) => {
      let msg: String = format!("Error while hashing, exited with error {}", xer);
      return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::InternalServerError);
    }
  };
  let query_result: Result<PgQueryResult, sqlx::Error> = query.build().bind(usr_sub_admin.get_id()).bind(pass).bind(usr_sub_admin.get_name())
    .bind(usr_sub_admin.get_address()).bind(usr_sub_admin.get_latiduted_longitude().0).bind(usr_sub_admin.get_latiduted_longitude().1)
    .bind(usr_sub_admin.get_phone_number()).bind(usr_sub_admin.get_role()).execute(db.get_database()).await;
  
  match query_result {
    Ok(xqr) => {
      let row_affect: u64 = xqr.rows_affected();
      let msg: String;
      let mut val: bool = false;
      let mut val_resp: validation::ValidationResponseType = validation::ValidationResponseType::QueryError;

      if row_affect > 0 {
        val = true;
        val_resp = validation::ValidationResponseType::Ok;
        msg = format!("Query Successful, rows affected {}", row_affect);
      } else {
        msg = String::from("Query Successful, but rows did not affected zero");
      }
      
      validation::ValidationOutcome::new(val, msg, val_resp)
    }
    Err(xer) => {
      let msg: String = format!("Query Unsuccessful, exited with error {}", xer);
      validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::QueryError)
    }
  }
}

//sign in true function
async fn res_sam_sign_in(db: &web::Data<Database>, usr_sub_admin: &user::UsrSignIn) -> Option<String> {
  let gen_query: String = if let Some(xgq) = user::Usr::SUBADMIN.gen_query(
    "SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )"
  ) { xgq } else {
    log_writeln!(String::from("Cannot generate farmer check query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_sub_admin.get_id()).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xqr)) => {
      if !xqr { 
        log_writeln!(format!("[SUB_ADMIN] sub admin of ID: {} do not exist", usr_sub_admin.get_id()));
        return None; 
      }
      
      let gen_query: String = if let Some(xgq) = user::Usr::SUBADMIN.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_sub_admin.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { 
            log_writeln!(format!("[SUB_ADMIN] Password is empty, of id {}", usr_sub_admin.get_id())); 
            return None; 
          }
          
          match verify(usr_sub_admin.get_password(), &xpqr) { 
            Ok(xbl) => { 
              if !xbl {
                log_writeln!(format!("[SUB_ADMIN] password of id {} did not match", usr_sub_admin.get_id()));
                return None;
              }
            },
            Err(xer) => {
              log_writeln!(format!("[SUB_ADMIN] password verification error, exited with error {}", xer));
              return None; 
            }
          }         
          
          generate_token(usr_sub_admin.get_id(), usr_sub_admin.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("[SUB_ADMIN] Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("[SUB_ADMIN] Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("[SUB_ADMIN] Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("[SUB_ADMIN] Query Did not ran, exited with error {}", xer));
      None
    }
  }
}

async fn res_adm_sign_in(db: &web::Data<Database>, usr_admin: &user::UsrSignIn) -> Option<String> {
  let gen_query: String = if let Some(xgq) = user::Usr::ADMIN.gen_query(
    "SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )"
  ) { xgq } else {
    log_writeln!(String::from("[ADMIN] Cannot generate farmer check query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_admin.get_id()).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xqr)) => {
      if !xqr { 
        log_writeln!(format!("[ADMIN] admin of ID: {} do not exist", usr_admin.get_id()));
        return None; 
      }
      
      let gen_query: String = if let Some(xgq) = user::Usr::ADMIN.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_admin.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { 
            log_writeln!(format!("[ADMIN] Password is empty, of id {}", usr_admin.get_id())); 
            return None; 
          }
          match verify(usr_admin.get_password(), &xpqr) { 
            Ok(xbl) => { 
              if !xbl {
                log_writeln!(format!("[ADMIN] password of id {} did not match", usr_admin.get_id()));
                return None;
              }
            },
            Err(xer) => {
              log_writeln!(format!("[ADMIN] password verification error, exited with error {}", xer));
              return None; 
            }
          }
          
          generate_token(usr_admin.get_id(), &usr_admin.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("[ADMIN] Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("[ADMIN] Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("[ADMIN] Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("[ADMIN] Query Did not ran, exited with error {}", xer));
      None
    }
  }
}

async fn res_check_usr(db: &web::Data<Database>, usr_role: &str, usr_id: &str) -> bool {
  let gen_query: Option<String> = match usr_role {
    "ADMIN" => user::Usr::ADMIN,
    "SUBADMIN" => user::Usr::SUBADMIN,
    _ => {
      log_writeln!(format!("[{}] provided role is not present, enter a valid one", usr_role));
      return false;
    }
  }.gen_query("SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )");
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

async fn res_show_sub_admin(db: &web::Data<Database>, usr_id: &str) -> Option<DisplaySubAdmin> {
  let gen_query: String = if let Some(xur) = user::Usr::SUBADMIN.gen_query("SELECT id, name, address, latitude, longitude, phone_num, role FROM $t WHERE id = $1") {
    xur
  } else { 
    log_writeln!(format!("[SUBADMIN] cannot generate sub admin query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<DisplaySubAdmin>, sqlx::Error> = query.build_query_as().bind(usr_id).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(xqr) => xqr,
    Err(xer) => {
      log_writeln!(format!("[SUBADMIN] query did not ran, exited with error {}", xer));
      None
    }
  }  
}

async fn res_show_admin(db: &web::Data<Database>, usr_id: &str) -> Option<DisplayAdmin> {
  let gen_query: String = if let Some(xur) = user::Usr::ADMIN.gen_query("SELECT id, name, address, latitude, longitude, phone_num, role FROM $t WHERE id = $1") {
    xur
  } else {
    log_writeln!(format!("[ADMIN] cannot generate admin query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<DisplayAdmin>, sqlx::Error> = query.build_query_as().bind(usr_id).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(xqr) => xqr,
    Err(xer) => {
      log_writeln!(format!("[ADMIN] query did not ran, exited with error {}", xer));
      None
    }
  }
}

//sign up
#[post("/sub-admin-sign-up")]
pub async fn sam_sign_up(db: web::Data<Database>, usr_sub_admin: web::Json<user::SubAdmin>) -> HttpResponse {
  let mut usr: user::SubAdmin = usr_sub_admin.into_inner();
  
  if usr.get_id().is_none() {
    let uuid: String = uuid::Uuid::new_v4().to_string();
    if let Err(xer) = usr.set_id(&uuid) { 
      log_writeln!(format!("[SUBADMIN] cannot set sub admin Id exited with error, {}", xer));
      return HttpResponse::InternalServerError().body("Sub Admin sign up, Id setup error ");
    };
  }
  
  let result: validation::ValidationOutcome = res_sam_sign_up(&db, &usr).await;
  
  if result.is_valid() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({
    "usr_id": usr.get_id(),
    "message": result.get_message(),
    "response_type": result.get_validation()
  }))
}

//sign in
#[post("/sub-admin-sign-in")]
pub async fn sam_sign_in(db: web::Data<Database>, usr_sub_admin: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_sub_admin.into_inner();
  let result: Option<String> = res_sam_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ 
    "token": result,
    "usr_id": usr.get_id()
  }))
}

#[post("/admin-sign-in")]
pub async fn adm_sign_in(db: web::Data<Database>, usr_admin: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_admin.into_inner();
  let result: Option<String> = res_adm_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ 
    "token": result,
    "usr_id": usr.get_id()
  }))
}

//update

// delete

// show
#[get("/sub-admin-acc-show/{usr_id}")]
pub async fn show_sub_admin(db: web::Data<Database>, usr_id: web::Path<String>) -> HttpResponse {
  let usr_id: String = usr_id.into_inner();
  let result: Option<DisplaySubAdmin> = res_show_sub_admin(&db, &usr_id).await;

  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(result)
}

#[get("/admin-acc-show/{usr_id}")]
pub async fn show_admin(db: web::Data<Database>, usr_id: web::Path<String>) -> HttpResponse {
  let usr_id: String = usr_id.into_inner();
  let result: Option<DisplayAdmin> = res_show_admin(&db, &usr_id).await;

  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(result)
}

#[get("/check_usr/{usr}/{usr_id}")]
pub async fn check_usr(db: web::Data<Database>, usr_params: web::Path<(String, String)>) -> HttpResponse {
  let usr: (String, String) = usr_params.into_inner();
  let boolean_result: bool = res_check_usr(&db, &usr.0, &usr.1).await;

  HttpResponse::Accepted().body(boolean_result.to_string())
}
