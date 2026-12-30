use std::io::Write;

use actix_web::{HttpResponse, get, post, web};
use bcrypt::verify;
use kisanslot::{auth::generate_token, log_writeln, model::{database::UsrDatabase, user::{self, DisplayCoordinator}, validation}};
use sqlx::{Postgres, QueryBuilder, postgres::PgQueryResult};


async fn res_cord_sign_up(db: &web::Data<UsrDatabase>, usr_coordinator: &user::Coordinator) -> validation::ValidationOutcome {
  let gen_query: String = if let Some(xstr) = user::Usr::COORDINATOR.gen_query(
    "INSERT INTO $t (id, password, name, address, latitude, longitude, phone_num, role) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"
  ) { xstr } else { 
    let msg: String = String::from("Cannot generate coordinator query");
    return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::InternalServerError);
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let cord_pass: &str = if let Some(xfp) = usr_coordinator.get_password() { xfp } else {
    let msg: String = String::from("Framer password cannot be null");
    return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::BadRequest);
  };
  let pass: String = match bcrypt::hash(cord_pass, bcrypt::DEFAULT_COST) {
    Ok(xps) => xps,
    Err(xer) => {
      let msg: String = format!("Error while hashing, exited with error {}", xer);
      return validation::ValidationOutcome::new(false, msg, validation::ValidationResponseType::InternalServerError);
    }
  };
  let query_result: Result<PgQueryResult, sqlx::Error> = query.build().bind(usr_coordinator.get_id()).bind(pass).bind(usr_coordinator.get_name())
    .bind(usr_coordinator.get_address()).bind(usr_coordinator.get_latiduted_longitude().0).bind(usr_coordinator.get_latiduted_longitude().1)
    .bind(usr_coordinator.get_phone_number()).bind(usr_coordinator.get_role()).execute(db.get_database()).await;
  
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


async fn res_cord_sign_in(db: &web::Data<UsrDatabase>, usr_coordinator: &user::UsrSignIn) -> Option<String> {
  let gen_query: String = if let Some(xgq) = user::Usr::COORDINATOR.gen_query(
    "SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )"
  ) { xgq } else {
    log_writeln!(String::from("Cannot generate farmer check query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_coordinator.get_id()).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xqr)) => {
      if !xqr { 
        log_writeln!(format!("[CO-ORDINATOR] coordinator of ID: {} do not exist", usr_coordinator.get_id()));
        return None; 
      }
      
      let gen_query: String = if let Some(xgq) = user::Usr::COORDINATOR.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_coordinator.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { 
            log_writeln!(format!("[CO-ORDINATOR] Password is empty, of id {}", usr_coordinator.get_id())); 
            return None; 
          }
          
          match verify(usr_coordinator.get_password(), &xpqr) { 
            Ok(xbl) => { 
              if !xbl {
                log_writeln!(format!("[CO-ORDINATOR] password of id {} did not match", usr_coordinator.get_id()));
                return None;
              }
            },
            Err(xer) => {
              log_writeln!(format!("[CO-ORDINATOR] password verification error, exited with error {}", xer));
              return None; 
            }
          }         
          
          generate_token(usr_coordinator.get_id(), usr_coordinator.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("[CO-ORDINATOR] Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("[CO-ORDINATOR] Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("[CO-ORDINATOR] Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("[CO-ORDINATOR] Query Did not ran, exited with error {}", xer));
      None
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

async fn res_show_coordinator(db: &web::Data<UsrDatabase>, usr_id: &str) -> Option<DisplayCoordinator> {
  let gen_query: String = if let Some(xur) = user::Usr::COORDINATOR.gen_query(
    "SELECT id, name, address, latitude, longitude, phone_num, role FROM $t WHERE id = $1") {
    xur
  } else {
    log_writeln!(format!("[CO-ORDINATOR] cannot generate coordinator query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<DisplayCoordinator>, sqlx::Error> = query.build_query_as().bind(usr_id).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(xqr) => xqr,
    Err(xer) => {
      log_writeln!(format!("[CO-ORDINATOR] query did not ran, exited with error {}", xer));
      None
    }
  }
}

#[post("/co-ordinator-sign-up")]
pub async fn cord_sign_up(db: web::Data<UsrDatabase>, usr_coordinator: web::Json<user::Coordinator>) -> HttpResponse {
  let mut usr: user::Coordinator = usr_coordinator.into_inner();

  if usr.get_id().is_none() {
    let uuid: String = uuid::Uuid::new_v4().to_string();

    if let Err(xer) = usr.set_id(&format!("CRD-{}", uuid)) {
      log_writeln!(format!("[CO-ORDINATOR] cannot set coordinator Id exited with error, {}", xer));
      return HttpResponse::InternalServerError().json(serde_json::json!({"error": "Coordinator sign up, Id set up error"}))
    }
  }
  
  let result: validation::ValidationOutcome = res_cord_sign_up(&db, &usr).await;
  
  if result.is_valid() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({
    "usr_id": usr.get_id(),
    "message": result.get_message(),
    "response_type": result.get_validation()
  }))
}


#[post("/co-ordinator-sign-in")]
pub async fn cord_sign_in(db: web::Data<UsrDatabase>, usr_coordinator: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_coordinator.into_inner();
  let result: Option<String> = res_cord_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ 
    "usr_id": usr.get_id(),
    "token": result 
  })) 
}

#[get("/check_usr/{usr_id}")]
pub async fn check_usr(db: web::Data<UsrDatabase>, usr_params: web::Path<String>) -> HttpResponse {
  let usr: String = usr_params.into_inner();
  let boolean_result: bool = res_check_usr(&db, &usr).await;

  HttpResponse::Accepted().body(boolean_result.to_string())
}

#[get("/co-ordinator-acc-show/{usr_id}")]
pub async fn show_coordinator(db: web::Data<UsrDatabase>, usr_id: web::Path<String>) -> HttpResponse {
  let usr_id: String = usr_id.into_inner();
  let result: Option<DisplayCoordinator> = res_show_coordinator(&db, &usr_id).await;

  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(result)
}