use std::env;
use std::fs;
use std::io::{Read, Write};

use crate::log_writeln;


pub fn load_env_data() -> Result<(), std::io::Error> {
  let env_file_name: &str = ".env";
  let mut env_file: fs::File = match fs::OpenOptions::new().read(true).open(env_file_name) {
    Ok(xenf) => xenf,
    Err(xer) => {
      log_writeln!(format!("[LOAD ENV DATA] cannot read {}, exited with error {}", env_file_name, xer));
      return Err(xer);
    }
  };
  let mut env_file_string: String = String::new();
  if let Err(xer) = env_file.read_to_string(&mut env_file_string) {
    log_writeln!(format!("[LOAD ENV DATA], error while writting data in the file, exited with error {}", xer));
    return Err(xer);
  };
  
  for xls in env_file_string.lines() {

    if xls.is_empty() || xls.starts_with('#') {
      continue;
    }
    
    let key_val: Option<(&str, &str)> = xls.split_once('=');
    
    if let Some((key, val)) = key_val {
      println!("Key: {} | Value: {}", key, val);
      unsafe {env::set_var(key, val);}
    }
  }
  
  Ok(())
}