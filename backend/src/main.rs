use actix_web::{HttpServer, App, web};
use kisanslot::handler::user::{adm_sign_in, cord_sign_up, fmr_sign_in, fmr_sign_up, sam_sign_in, sam_sign_up};
use reqwest::Client;

#[actix_web::main]
async fn main() -> Result<(), std::io::Error> {
  let client: web::Data<Client> = web::Data::new(Client::new());
  
  HttpServer::new(move||{
    App::new().app_data(web::Data::clone(&client))
      .service(
        web::scope("/kisanslot").service(
          web::scope("/authentication").service(fmr_sign_up).service(fmr_sign_in)
            .service(cord_sign_up).service(cord_sign_up).service(sam_sign_up)
            .service(sam_sign_in).service(adm_sign_in)
        )
      )
  }).bind(("localhost", 8080))?.run().await
}
