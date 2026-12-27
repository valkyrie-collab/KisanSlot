use crate::model::genquery;

pub enum Usr {
  FARMER, COORDINATOR, SUBADMIN, ADMIN
}

impl Usr {
  pub fn gen_query(&self, query: &str) -> Option<String> {
    let whos: Vec<&str>;

    match self {
      Usr::FARMER => {
        whos = vec!["usr_farmer"];
        genquery::query_generate(&whos, query)
      },
      Usr::COORDINATOR => {
        whos = vec!["usr_coordinator"];
        genquery::query_generate(&whos, query)
      },
      Usr::SUBADMIN => {
        whos = vec!["usr_sub_admin"];
        genquery::query_generate(&whos, query)
      },
      Usr::ADMIN => {
        whos = vec!["usr_admin"];
        genquery::query_generate(&whos, query)
      }
    }
  }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Farmer {
  id: String,
  password: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct DisplayFarmer {
  id: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

impl Farmer {
  pub fn new() -> Farmer {
    Farmer { 
      id: String::with_capacity(40),
      password: String::with_capacity(50),
      name: String::with_capacity(100), 
      address: Vec::with_capacity(6),
      latitude: 0.0,
      longitude: 0.0,
      phone_num: String::with_capacity(10),
      role: String::from("FARMER")
    }
  }
  
  pub fn new_with_value(id: String, name: String, pass: String, address: Vec<String>, ph_num: String, lat: f32, lgt: f32) -> Farmer {
    Farmer { id: id, name: name, password: pass, address: address, phone_num: ph_num, latitude: lat, longitude: lgt, role: String::from("FARMER") }
  }
  
  pub fn set_id(&mut self, id: &str) -> Result<(), std::io::Error> {
    if !self.id.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if id.len() > 40 { return Err(std::io::Error::other("Size of id exceeded 40, threashold")); }
    
    self.id.push_str(id);
    Ok(())
  }
  
  pub fn set_new_id(&mut self, id: String) { self.id = id }
  
  pub fn set_password(&mut self, pass: &str) -> Result<(), std::io::Error> {
    if !self.password.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if pass.len() > 50 { return Err(std::io::Error::other("Size of password exceeded 50, threashold")); }
    
    self.password.push_str(pass);
    Ok(())
  }
  
  pub fn set_new_password(&mut self, pass: String) { self.password = pass }
  
  pub fn set_name(&mut self, name: &str) -> Result<(), std::io::Error> {
    if !self.name.is_empty() { return Err(std::io::Error::other("Name is not empty to push new value")); }
    if name.len() > 100 { return Err(std::io::Error::other("Size of name exceeded 100, threashold")); }
    
    self.name.push_str(name);
    Ok(())
  }
  
  pub fn set_new_name(&mut self, name: String) { self.name = name }
  
  pub fn set_addres(&mut self, adr_one: &str, adr_two: &str, ste: &str, city: &str, pin: &str, dist: &str) -> Result<(), std::io::Error> {
    if !self.address.is_empty() { return Err(std::io::Error::other("Address is not empty")) }
    
    let list_adr: [&str; 6] = [adr_one, adr_two, dist, city, ste, pin];
    let temp_adr: &mut Vec<String> = &mut self.address;
    let mut count: usize = 0;
    
    for xadr in list_adr {
      if xadr.len() > 200 { return Err(std::io::Error::other(format!("Size of {} exceeded 200, threashold", xadr))); }
      
      temp_adr[count] = String::from(xadr);
      count += 1;
    }

    Ok(())
  }
  
  pub fn set_new_address(&mut self, adr_one: String, adr_two: String, ste: String, city: String, pin: String, dist: String) {
    self.address = vec![adr_one, adr_two, dist, city, ste, pin];
  }
  
  pub fn set_latitude_longitude(&mut self, lat: f32, lot: f32) -> Result<(), std::io::Error> {
    if lat > 90.0 && lat < -90.0 { return Err(std::io::Error::other("Size of latitude is not in range between -90 and 90")); }
    if lot > 180.0 && lot < -180.0 { return Err(std::io::Error::other("Size of latitude is not in range between -180 and 180")); }
    
    self.latitude = lat;
    self.longitude = lot;

    Ok(())
  }
  
  pub fn set_phone_number(&mut self, ph_no: &str) -> Result<(), std::io::Error> {
    if !ph_no.is_empty() { return Err(std::io::Error::other("Phone number is not empty")); }
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num.push_str(ph_no);
    Ok(())
  }
  
  pub fn set_new_phone_number(&mut self, ph_no: String) -> Result<(), std::io::Error> {
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num = ph_no;
    
    Ok(())
  }
  
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
  
  pub fn get_password(&self) -> Option<&str> {
    if self.password.is_empty() { return None; }
    Some(&self.password)
  }
}

impl DisplayFarmer {
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Coordinator {
  id: String,
  password: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct DisplayCoordinator {
  id: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

impl Coordinator {
  pub fn new() -> Coordinator {
    Coordinator { 
      id: String::with_capacity(40), 
      password: String::with_capacity(50),
      name: String::with_capacity(100), 
      address: Vec::with_capacity(6),
      latitude: 0.0,
      longitude: 0.0,
      phone_num: String::with_capacity(10),
      role: String::from("COORDINATOR")
    }
  }
  
  pub fn new_with_value(id: String, name: String, pass: String, address: Vec<String>, ph_num: String, lat: f32, lgt: f32) -> Coordinator {
    Coordinator { id: id, name: name, password: pass, address: address, phone_num: ph_num, latitude: lat, longitude: lgt, role: String::from("COORDINATOR") }
  }
  
  pub fn set_id(&mut self, id: &str) -> Result<(), std::io::Error> {
    if !self.id.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if id.len() > 40 { return Err(std::io::Error::other("Size of id exceeded 40, threashold")); }
    
    self.id.push_str(id);
    Ok(())
  }
  
  pub fn set_new_id(&mut self, id: String) { self.id = id }
  
  pub fn set_password(&mut self, pass: &str) -> Result<(), std::io::Error> {
    if !self.password.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if pass.len() > 50 { return Err(std::io::Error::other("Size of password exceeded 50, threashold")); }
    
    self.password.push_str(pass);
    Ok(())
  }
  
  pub fn set_new_password(&mut self, pass: String) { self.password = pass }
  
  pub fn set_name(&mut self, name: &str) -> Result<(), std::io::Error> {
    if !self.name.is_empty() { return Err(std::io::Error::other("Name is not empty to push new value")); }
    if name.len() > 100 { return Err(std::io::Error::other("Size of name exceeded 100, threashold")); }
    
    self.name.push_str(name);
    Ok(())
  }
  
  pub fn set_new_name(&mut self, name: String) { self.name = name }
  
  pub fn set_addres(&mut self, adr_one: &str, adr_two: &str, ste: &str, city: &str, pin: &str, dist: &str) -> Result<(), std::io::Error> {
    if !self.address.is_empty() { return Err(std::io::Error::other("Address is not empty")) }
    
    let list_adr: [&str; 6] = [adr_one, adr_two, dist, city, ste, pin];
    let temp_adr: &mut Vec<String> = &mut self.address;
    let mut count: usize = 0;
    
    for xadr in list_adr {
      if xadr.len() > 200 { return Err(std::io::Error::other(format!("Size of {} exceeded 200, threashold", xadr))); }
      
      temp_adr[count] = String::from(xadr);
      count += 1;
    }

    Ok(())
  }
  
  pub fn set_new_address(&mut self, adr_one: String, adr_two: String, ste: String, city: String, pin: String, dist: String) {
    self.address = vec![adr_one, adr_two, dist, city, ste, pin];
  }
  
  pub fn set_latitude_longitude(&mut self, lat: f32, lot: f32) -> Result<(), std::io::Error> {
    if lat > 90.0 && lat < -90.0 { return Err(std::io::Error::other("Size of latitude is not in range between -90 and 90")); }
    if lot > 180.0 && lot < -180.0 { return Err(std::io::Error::other("Size of latitude is not in range between -180 and 180")); }
    
    self.latitude = lat;
    self.longitude = lot;

    Ok(())
  }
  
  pub fn set_phone_number(&mut self, ph_no: &str) -> Result<(), std::io::Error> {
    if !ph_no.is_empty() { return Err(std::io::Error::other("Phone number is not empty")); }
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num.push_str(ph_no);
    Ok(())
  }
  
  pub fn set_new_phone_number(&mut self, ph_no: String) -> Result<(), std::io::Error> {
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num = ph_no;
    
    Ok(())
  }
  
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
  
  pub fn get_password(&self) -> Option<&str> {
    if self.password.is_empty() { return None; }
    Some(&self.password)
  }
}

impl DisplayCoordinator {
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct SubAdmin {
  id: String,
  password: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct DisplaySubAdmin {
  id: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

impl SubAdmin {
  pub fn new() -> SubAdmin {
    SubAdmin { 
      id: String::with_capacity(40), 
      password: String::with_capacity(50),
      name: String::with_capacity(100), 
      address: Vec::with_capacity(6),
      latitude: 0.0,
      longitude: 0.0,
      phone_num: String::with_capacity(10),
      role: String::from("SUBADMIN")
    }
  }
  
  pub fn new_with_value(id: String, name: String, pass: String, address: Vec<String>, ph_num: String, lat: f32, lgt: f32) -> SubAdmin {
    SubAdmin { id: id, name: name, password: pass, address: address, phone_num: ph_num, latitude: lat, longitude: lgt, role: String::from("SUBADMIN") }
  }
  
  pub fn set_id(&mut self, id: &str) -> Result<(), std::io::Error> {
    if !self.id.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if id.len() > 40 { return Err(std::io::Error::other("Size of id exceeded 40, threashold")); }
    
    self.id.push_str(id);
    Ok(())
  }
    
  pub fn set_new_id(&mut self, id: String) { self.id = id }
  
  pub fn set_password(&mut self, pass: &str) -> Result<(), std::io::Error> {
    if !self.password.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if pass.len() > 50 { return Err(std::io::Error::other("Size of password exceeded 50, threashold")); }
    
    self.password.push_str(pass);
    Ok(())
  }
  
  pub fn set_new_password(&mut self, pass: String) { self.password = pass }
  
  pub fn set_name(&mut self, name: &str) -> Result<(), std::io::Error> {
    if !self.name.is_empty() { return Err(std::io::Error::other("Name is not empty to push new value")); }
    if name.len() > 100 { return Err(std::io::Error::other("Size of name exceeded 100, threashold")); }
    
    self.name.push_str(name);
    Ok(())
  }
  
  pub fn set_new_name(&mut self, name: String) { self.name = name }
  
  pub fn set_addres(&mut self, adr_one: &str, adr_two: &str, ste: &str, city: &str, pin: &str, dist: &str) -> Result<(), std::io::Error> {
    if !self.address.is_empty() { return Err(std::io::Error::other("Address is not empty")) }
    
    let list_adr: [&str; 6] = [adr_one, adr_two, dist, city, ste, pin];
    let temp_adr: &mut Vec<String> = &mut self.address;
    let mut count: usize = 0;
    
    for xadr in list_adr {
      if xadr.len() > 200 { return Err(std::io::Error::other(format!("Size of {} exceeded 200, threashold", xadr))); }
      
      temp_adr[count] = String::from(xadr);
      count += 1;
    }

    Ok(())
  }
  
  pub fn set_new_address(&mut self, adr_one: String, adr_two: String, ste: String, city: String, pin: String, dist: String) {
    self.address = vec![adr_one, adr_two, dist, city, ste, pin];
  }
  
  pub fn set_latitude_longitude(&mut self, lat: f32, lot: f32) -> Result<(), std::io::Error> {
    if lat > 90.0 && lat < -90.0 { return Err(std::io::Error::other("Size of latitude is not in range between -90 and 90")); }
    if lot > 180.0 && lot < -180.0 { return Err(std::io::Error::other("Size of latitude is not in range between -180 and 180")); }
    
    self.latitude = lat;
    self.longitude = lot;

    Ok(())
  }
  
  pub fn set_phone_number(&mut self, ph_no: &str) -> Result<(), std::io::Error> {
    if !ph_no.is_empty() { return Err(std::io::Error::other("Phone number is not empty")); }
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num.push_str(ph_no);
    Ok(())
  }
  
  pub fn set_new_phone_number(&mut self, ph_no: String) -> Result<(), std::io::Error> {
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num = ph_no;
    
    Ok(())
  }
  
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
  
  pub fn get_password(&self) -> Option<&str> {
    if self.password.is_empty() { return None; }
    Some(&self.password)
  }
}

impl DisplaySubAdmin {
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Admin {
  id: String,
  password: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct DisplayAdmin {
  id: String,
  name: String,
  address: Vec<String>,
  latitude: f32,
  longitude: f32,
  phone_num: String,
  role: String
}

impl Admin {
  pub fn new() -> Admin {
    Admin { 
      id: String::with_capacity(40), 
      password: String::with_capacity(50),
      name: String::with_capacity(100), 
      address: Vec::with_capacity(6),
      latitude: 0.0,
      longitude: 0.0,
      phone_num: String::with_capacity(10),
      role: String::from("ADMIN")
    }
  }
  
  pub fn new_with_value(id: String, name: String, pass: String, address: Vec<String>, ph_num: String, lat: f32, lgt: f32) -> Admin {
    Admin { id: id, name: name, password: pass, address: address, phone_num: ph_num, latitude: lat, longitude: lgt, role: String::from("ADMIN") }
  }
  
  pub fn set_id(&mut self, id: &str) -> Result<(), std::io::Error> {
    if !self.id.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if id.len() > 40 { return Err(std::io::Error::other("Size of id exceeded 40, threashold")); }
    
    self.id.push_str(id);
    Ok(())
  }
    
  pub fn set_new_id(&mut self, id: String) { self.id = id }
  
  pub fn set_password(&mut self, pass: &str) -> Result<(), std::io::Error> {
    if !self.password.is_empty() { return Err(std::io::Error::other("Id is not empty to push new value")); }
    if pass.len() > 50 { return Err(std::io::Error::other("Size of password exceeded 50, threashold")); }
    
    self.password.push_str(pass);
    Ok(())
  }
  
  pub fn set_new_password(&mut self, pass: String) { self.password = pass }
  
  pub fn set_name(&mut self, name: &str) -> Result<(), std::io::Error> {
    if !self.name.is_empty() { return Err(std::io::Error::other("Name is not empty to push new value")); }
    if name.len() > 100 { return Err(std::io::Error::other("Size of name exceeded 100, threashold")); }
    
    self.name.push_str(name);
    Ok(())
  }
  
  pub fn set_new_name(&mut self, name: String) { self.name = name }
  
  pub fn set_addres(&mut self, adr_one: &str, adr_two: &str, ste: &str, city: &str, pin: &str, dist: &str) -> Result<(), std::io::Error> {
    if !self.address.is_empty() { return Err(std::io::Error::other("Address is not empty")) }
    
    let list_adr: [&str; 6] = [adr_one, adr_two, dist, city, ste, pin];
    let temp_adr: &mut Vec<String> = &mut self.address;
    let mut count: usize = 0;
    
    for xadr in list_adr {
      if xadr.len() > 200 { return Err(std::io::Error::other(format!("Size of {} exceeded 200, threashold", xadr))); }
      
      temp_adr[count] = String::from(xadr);
      count += 1;
    }

    Ok(())
  }
  
  pub fn set_new_address(&mut self, adr_one: String, adr_two: String, ste: String, city: String, pin: String, dist: String) {
    self.address = vec![adr_one, adr_two, dist, city, ste, pin];
  }
  
  pub fn set_latitude_longitude(&mut self, lat: f32, lot: f32) -> Result<(), std::io::Error> {
    if lat > 90.0 && lat < -90.0 { return Err(std::io::Error::other("Size of latitude is not in range between -90 and 90")); }
    if lot > 180.0 && lot < -180.0 { return Err(std::io::Error::other("Size of latitude is not in range between -180 and 180")); }
    
    self.latitude = lat;
    self.longitude = lot;

    Ok(())
  }
  
  pub fn set_phone_number(&mut self, ph_no: &str) -> Result<(), std::io::Error> {
    if !ph_no.is_empty() { return Err(std::io::Error::other("Phone number is not empty")); }
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num.push_str(ph_no);
    Ok(())
  }
  
  pub fn set_new_phone_number(&mut self, ph_no: String) -> Result<(), std::io::Error> {
    if ph_no.len() > 10 { return Err(std::io::Error::other("Phone number cannot be greater than 10 digit")); }
    
    self.phone_num = ph_no;
    
    Ok(())
  }
  
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
  
  pub fn get_password(&self) -> Option<&str> {
    if self.password.is_empty() { return None; }
    Some(&self.password)
  }
}

impl DisplayAdmin {
  pub fn get_id(&self) -> Option<&str> {
    if self.id.is_empty() { return None }
    
    Some(&self.id)
  }
  
  pub fn get_name(&self) -> Option<&str> {
    if self.name.is_empty() { return None; }
    
    Some(&self.name)
  }
  
  pub fn get_address(&self) -> Option<&[String]> {
    if self.address.is_empty() { return None; }
    
    Some(&self.address)
  }
  
  pub fn get_latiduted_longitude(&self) -> (f32, f32) {
    (f32::clone(&self.latitude), f32::clone(&self.longitude))
  }
  
  pub fn get_phone_number(&self) -> Option<u32> {
    if self.phone_num.is_empty() { return None; }
    if let Ok(xpn) = self.phone_num.parse::<u32>() { Some(xpn) } else { None }
  }
  
  pub fn get_role(&self) -> &str {
    &self.role
  }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct UsrSignIn {
  id: String,
  password: String,
  role: String
}

impl UsrSignIn {
  pub fn new(id: String, pass: String, rol: String) -> UsrSignIn {
    UsrSignIn { id: id, password: pass, role: rol }
  }
  
  pub fn get_id(&self) -> &str { &self.id }
  
  pub fn get_password(&self) -> &str { &self.password }
  
  pub fn get_role(&self) -> &str { &self.role }
}