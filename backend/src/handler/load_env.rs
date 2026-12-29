use std::env;
use std::fs;
use std::io::Read;


pub fn load_env_data() -> Result<(), std::io::Error> {
  let mut env_file: fs::File = fs::OpenOptions::new().read(true).open("static.env")?;
  let mut env_file_string: String = String::new();
  
  env_file.read_to_string(&mut env_file_string)?;
  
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