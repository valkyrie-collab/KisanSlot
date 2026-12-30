use actix_web::{App, HttpResponse, HttpServer, http::header::{self, HeaderName}, middleware::from_fn, web};
use actix_web_httpauth::middleware::HttpAuthentication;
use kisanslot::{auth::{required_admin, validate_token}, handler::{load_env, user::{adm_sign_in, cord_sign_in, cord_sign_up, fmr_sign_in, fmr_sign_up, hello_website, sam_sign_in, sam_sign_up, show_admin, show_farmer, show_sub_admin}}};
use reqwest::Client;

#[actix_web::main]
async fn main() -> Result<(), std::io::Error> {
  load_env::load_env_data()?;
  
  let client: web::Data<Client> = web::Data::new(Client::new());
  
  HttpServer::new(move||{
    let json_data: web::JsonConfig = web::JsonConfig::default().limit(262000).error_handler(
      |xer, _req| actix_web::error::InternalError::from_response(xer, HttpResponse::Conflict().finish()).into()
    );
    let cors: actix_cors::Cors = actix_cors::Cors::default().allowed_origin("http://localhost:5173")
      .allowed_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT, HeaderName::from_static("ngrok-skip-browser-warning")])
      .allowed_methods(["GET", "PUT", "DELETE", "POST", "OPTIONS"]).max_age(3600);
    
    App::new().wrap(cors).app_data(web::Data::clone(&client)).app_data(json_data)
      .service(hello_website).service(
        web::scope("/kisanslot").service(
          web::scope("/authentication").service(adm_sign_in).service(cord_sign_in)
            .service(fmr_sign_in).service(sam_sign_in)
        ).service(
          web::scope("/authorization").wrap(from_fn(required_admin)).wrap(HttpAuthentication::with_fn(validate_token))
            .service(cord_sign_up).service(fmr_sign_up).service(sam_sign_up)
        ).service(
          web::scope("/sub-admin").wrap(HttpAuthentication::bearer(validate_token)).service(show_sub_admin)
        ).service(
          web::scope("/admin").wrap(HttpAuthentication::bearer(validate_token)).service(show_admin)
        ).service(
          web::scope("/farmer").wrap(HttpAuthentication::bearer(validate_token)).service(show_farmer)
        )
      )
  }).bind(("localhost", 8080))?.run().await
}
