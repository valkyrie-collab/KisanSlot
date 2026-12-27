use std::io::Write;

use actix_web::{HttpResponse, web, post};
use bcrypt::verify;
use kisanslot::{auth::generate_token, log_writeln, model::{database::Database, user, validation}};
use sqlx::{Postgres, QueryBuilder, postgres::PgQueryResult};

//sign up true function
async fn res_fmr_sign_up(db: &web::Data<Database>, usr_farmer: &user::Farmer) -> validation::ValidationOutcome {
  let gen_query: String = if let Some(xstr) = user::Usr::FARMER.gen_query(
    "INSERT INTO $t (id, password, name, address, latitude, longitude, phone_num, role) VALUES ($1, $2, $3, $4, $5, $6, $7)"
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
    .bind(usr_farmer.get_phone_number().unwrap_or_default() as i64).bind(usr_farmer.get_role()).execute(db.get_database()).await;
  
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

async fn res_cord_sign_up(db: &web::Data<Database>, usr_coordinator: &user::Coordinator) -> validation::ValidationOutcome {
  let gen_query: String = if let Some(xstr) = user::Usr::COORDINATOR.gen_query(
    "INSERT INTO $t (id, password, name, address, latitude, longitude, phone_num, role) VALUES ($1, $2, $3, $4, $5, $6, $7)"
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
    .bind(usr_coordinator.get_phone_number().unwrap_or_default() as i64).bind(usr_coordinator.get_role()).execute(db.get_database()).await;
  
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

async fn res_sam_sign_up(db: &web::Data<Database>, usr_sub_admin: &user::SubAdmin) -> validation::ValidationOutcome {
  let gen_query: String = if let Some(xstr) = user::Usr::SUBADMIN.gen_query(
    "INSERT INTO $t (id, password, name, address, latitude, longitude, phone_num, role) VALUES ($1, $2, $3, $4, $5, $6, $7)"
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
    .bind(usr_sub_admin.get_phone_number().unwrap_or_default() as i64).bind(usr_sub_admin.get_role()).execute(db.get_database()).await;
  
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
async fn res_fmr_sign_in(db: &web::Data<Database>, usr_farmer: &user::UsrSignIn) -> Option<String> {
  let gen_query: String = if let Some(xgq) = user::Usr::FARMER.gen_query(
    "SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )"
  ) { xgq } else {
    log_writeln!(String::from("Cannot generate farmer check query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_farmer.get_id()).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xqr)) => {
      if !xqr { return None; }
      
      let gen_query: String = if let Some(xgq) = user::Usr::FARMER.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_farmer.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { return None; }
          if !verify(usr_farmer.get_password(), &xpqr).unwrap_or_default() { return None; }
          
          generate_token(usr_farmer.get_id(), usr_farmer.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("Query Did not ran, exited with error {}", xer));
      None
    }
  }
}

async fn res_cord_sign_in(db: &web::Data<Database>, usr_coordinator: &user::UsrSignIn) -> Option<String> {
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
      if !xqr { return None; }
      
      let gen_query: String = if let Some(xgq) = user::Usr::COORDINATOR.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_coordinator.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { return None; }
          if !verify(usr_coordinator.get_password(), &xpqr).unwrap_or_default() { return None; }
          
          generate_token(usr_coordinator.get_id(), usr_coordinator.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("Query Did not ran, exited with error {}", xer));
      None
    }
  }
}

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
      if !xqr { return None; }
      
      let gen_query: String = if let Some(xgq) = user::Usr::SUBADMIN.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_sub_admin.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { return None; }
          if !verify(usr_sub_admin.get_password(), &xpqr).unwrap_or_default() { return None; }
          
          generate_token(usr_sub_admin.get_id(), usr_sub_admin.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("Query Did not ran, exited with error {}", xer));
      None
    }
  }
}

async fn res_adm_sign_in(db: &web::Data<Database>, usr_admin: &user::UsrSignIn) -> Option<String> {
  let gen_query: String = if let Some(xgq) = user::Usr::ADMIN.gen_query(
    "SELECT EXISTS ( SELECT 1 FROM $t WHERE id = $1 )"
  ) { xgq } else {
    log_writeln!(String::from("Cannot generate farmer check query"));
    return None;
  };
  let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
  let query_result: Result<Option<bool>, sqlx::Error> = query.build_query_scalar().bind(usr_admin.get_id()).fetch_optional(db.get_database()).await;

  match query_result {
    Ok(Some(xqr)) => {
      if !xqr { return None; }
      
      let gen_query: String = if let Some(xgq) = user::Usr::ADMIN.gen_query("SELECT password FROM $t WHERE id = $1") { xgq } else { return None; };
      let mut query: QueryBuilder<Postgres> = QueryBuilder::new(&gen_query);
      let pass_query_result: Result<Option<String>, sqlx::Error> = query.build_query_scalar().bind(usr_admin.get_id()).fetch_optional(db.get_database()).await;
      
      match pass_query_result {
        Ok(Some(xpqr)) => {
          if xpqr.is_empty() { return None; }
          if !verify(usr_admin.get_password(), &xpqr).unwrap_or_default() { return None; }
          
          generate_token(usr_admin.get_id(), usr_admin.get_role()).await
        }
        Ok(None) => {
          log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
          None
        },
        Err(xer) => {
          log_writeln!(format!("Query Did not ran, exited with error {}", xer));
          None
        }
      }
    }
    Ok(None) => {
      log_writeln!(String::from("Did not get Fetch result after query ran successfully"));
      None
    }
    Err(xer) => {
      log_writeln!(format!("Query Did not ran, exited with error {}", xer));
      None
    }
  }
}

//sign up
#[post("/farmer-sign-up")]
pub async fn fmr_sign_up(db: web::Data<Database>, usr_farmer: web::Json<user::Farmer>) -> HttpResponse {
  let usr: user::Farmer = usr_farmer.into_inner();
  let result: validation::ValidationOutcome = res_fmr_sign_up(&db, &usr).await;
  
  if result.is_valid() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({
    "message": result.get_message(),
    "response_type": result.get_validation()
  }))
}

#[post("/co-ordinator-sign-up")]
pub async fn cord_sign_up(db: web::Data<Database>, usr_coordinator: web::Json<user::Coordinator>) -> HttpResponse {
  let usr: user::Coordinator = usr_coordinator.into_inner();
  let result: validation::ValidationOutcome = res_cord_sign_up(&db, &usr).await;
  
  if result.is_valid() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({
    "message": result.get_message(),
    "response_type": result.get_validation()
  }))
}

#[post("/sub-admin-sign-up")]
pub async fn sam_sign_up(db: web::Data<Database>, usr_sub_admin: web::Json<user::SubAdmin>) -> HttpResponse {
  let usr: user::SubAdmin = usr_sub_admin.into_inner();
  let result: validation::ValidationOutcome = res_sam_sign_up(&db, &usr).await;
  
  if result.is_valid() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({
    "message": result.get_message(),
    "response_type": result.get_validation()
  }))
}

//sign in
#[post("/farmer-sign-in")]
pub async fn fmr_sign_in(db: web::Data<Database>, usr_farmer: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_farmer.into_inner();
  let result: Option<String> = res_fmr_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ "token": result }))
}

#[post("/co-ordinator-sign-in")]
pub async fn cord_sign_in(db: web::Data<Database>, usr_coordinator: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_coordinator.into_inner();
  let result: Option<String> = res_cord_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ "token": result })) 
}

#[post("/sub-admin-sign-in")]
pub async fn sam_sign_in(db: web::Data<Database>, usr_sub_admin: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_sub_admin.into_inner();
  let result: Option<String> = res_sam_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ "token": result })) 
}

#[post("/admin-sign-in")]
pub async fn adm_sign_in(db: web::Data<Database>, usr_admin: web::Json<user::UsrSignIn>) -> HttpResponse {
  let usr: user::UsrSignIn = usr_admin.into_inner();
  let result: Option<String> = res_adm_sign_in(&db, &usr).await;
  
  if !result.is_none() { HttpResponse::Ok() } else { HttpResponse::BadRequest() }.json(serde_json::json!({ "token": result }))
}
