use std::env;
use std::io::Write;

use actix_web::{web, App, HttpServer, HttpResponse};
use sqlx::{PgPool, postgres::PgPoolOptions};
use kisanslot::{handler::load_env, log_writeln, model::database::Database};

use crate::operation::{adm_sign_in, check_usr, sam_sign_in, sam_sign_up, show_admin, show_sub_admin};

mod operation;
#[actix_web::main]
async fn main() -> Result<(), std::io::Error> {
  load_env::load_env_data()?;
  
  let url_dest: &str = "users_db?sslmode=require";
  let name: Option<String> = Some(String::from("Avian Postgres users_db"));
  let url: String = match env::var("P_URL") {
    Ok(xur) => xur,
    Err(xer) => {
      log_writeln!(format!("[USER SERVER] Cannot read postgres url, exited with error {}", xer));
      return Err(std::io::Error::other("Did not found Postgres URL"));
    }
  };
  let usr_url: String = format!("{}/{}", url, url_dest);
  let postgres_pool: PgPool = match PgPoolOptions::new().max_connections(2).connect(&usr_url).await {
    Ok(xppl) => xppl,
    Err(xer) => {
      log_writeln!(format!("[USER SERVER] Cannot connect with postgres-SQL with the given postgres url {}, exited with {}", &usr_url, xer));
      return Err(std::io::Error::other("Postgres SQL server refuse to connect with given url"));
    }
  };
  let pg_dbms: web::Data<Database> = web::Data::new(Database::new(name, Some(url), postgres_pool));
  //.service(fmr_sign_up).service(cord_sign_up) for their respective server
  
  HttpServer::new(move || {
    let json_data: web::JsonConfig = web::JsonConfig::default().limit(262000).error_handler(
      |xer, _req| actix_web::error::InternalError::from_response(xer, HttpResponse::Conflict().finish()).into()
    );
    App::new().app_data(json_data).app_data(web::Data::clone(&pg_dbms)).service(
      web::scope("/admin").service(
        web::scope("/authentication").service(adm_sign_in).service(check_usr)
      ).service(
        web::scope("/show").service(show_admin)
      )
    ).service(
      web::scope("/sub-admin").service(
        web::scope("/authorization").service(sam_sign_up) 
      ).service(
        web::scope("/authentication").service(sam_sign_in).service(check_usr)
      ).service(
        web::scope("/show").service(show_sub_admin)
      )
    )
  }).bind(("localhost", 8081))?.run().await
}