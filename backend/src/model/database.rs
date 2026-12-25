use sqlx::PgPool;

pub struct Database {
  name: Option<String>,
  url: Option<String>,
  pg_pool: PgPool
}

impl Database {
  pub fn new(name: Option<String>, url: Option<String>, postgres_pool: PgPool) -> Database {
    Database { name: name, url: url, pg_pool: postgres_pool }
  }
  
  pub fn get_database(&self) -> &PgPool {
    &self.pg_pool
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if let Some(xsr) = &self.name.as_ref() { Some(xsr) } else { None }
  }
  
  pub fn get_url(&self) -> Option<&str> {
    if let Some(xsr) = &self.url.as_ref() { Some(xsr) } else { None }
  }
}