mod operation;

use std::env;
use std::io::{self, Write};

use actix_web::{App, HttpResponse, HttpServer, web};
use kisanslot::model::database;
use kisanslot::{handler::load_env, log_writeln};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::operation::{check_usr, cord_sign_in, cord_sign_up, show_coordinator};

#[actix_web::main]
async fn main() -> Result<(), std::io::Error> {
  load_env::load_env_data()?;
  
  let usr_url_dest: &str = "users_db?sslmode=require";
  let sector_url_dest: &str = "sector_db?sslmode=require";
  let usr_name: Option<String> = Some(String::from("Avian Postgres users_db"));
  let scr_name: Option<String> = Some(String::from("Avian postgres sector_db"));
  let url: String = match env::var("P_URL") {
    Ok(xurl) => xurl,
    Err(xer) => {
      let msg: String = format!("Cannot fetch postgres url from env file, exited with error {}", xer);
      
      log_writeln!(format!("[CO-ORDINATOR] {}", msg));
      
      let io_err: io::Error = io::Error::other(msg);
      
      return Err(io_err);
    }
  };
  
  let usr_db_url: String = format!("{}/{}", url, usr_url_dest);
  let scr_db_url: String = format!("{}/{}", url, sector_url_dest);
  
  let usr_db: PgPool = match PgPoolOptions::default().max_connections(2).connect(&usr_db_url).await {
    Ok(xud) => xud,
    Err(xer) => {
      log_writeln!(format!("[CO-ORDINATOR] cannot connect with users_db, exited with error {}", xer));
      return Err(io::Error::other("users_db connection err"))
    }
  };
  
  let scr_db: PgPool = match PgPoolOptions::default().max_connections(2).connect(&scr_db_url).await {
    Ok(xud) => xud,
    Err(xer) => {
      log_writeln!(format!("[CO-ORDINATOR] cannot connect with sector_db, exited with error {}", xer));
      return Err(io::Error::other("sector_db connection error"));
    }
  };
  
  let usr_db_data: web::Data<database::UsrDatabase> = web::Data::new(database::UsrDatabase::new(usr_name, Some(usr_db_url), usr_db));
  let scr_db_data: web::Data<database::SectorDatabase> = web::Data::new(database::SectorDatabase::new(scr_name, Some(scr_db_url), scr_db));
  
  HttpServer::new(move || {
    let json_config: web::JsonConfig = web::JsonConfig::default().limit(262000).error_handler(
      |xer, _req| actix_web::error::InternalError::from_response(xer, HttpResponse::Conflict().finish()).into()
    );
    
    App::new().app_data(json_config).app_data(web::Data::clone(&usr_db_data)).app_data(web::Data::clone(&scr_db_data))
      .service(
        web::scope("/farmer").service(
          web::scope("/authorization").service(cord_sign_up)
        ).service(
          web::scope("/authentication").service(cord_sign_in).service(check_usr)//check user service need to be added
        ).service(
          web::scope("/show").service(show_coordinator)
        )
      )
  }).bind(("localhost", 8083))?.run().await
}