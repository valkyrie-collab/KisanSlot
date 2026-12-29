#[macro_export]
macro_rules! log_writeln {
  ($info: expr) => {{
    let local_time: String = ::time::OffsetDateTime::now_utc()
      .format(&::time::format_description::well_known::Rfc3339).unwrap_or(String::from("unknown-time"));
    let info_string: String = $info;
    let open_file: Result<::std::fs::File, ::std::io::Error> = ::std::fs::OpenOptions::new().create(true).read(true).append(true).open("backend.log");
    let val: String = format!("{} [INFO] {}\n", local_time, info_string);
    
    match open_file {
      Ok(mut xof) => {
        if let Err(xer) = xof.write_all(val.as_bytes()) {
          println!("Cannot write in backend.log, exited with error {}", xer);
        }
      },
      Err(xer) => println!("Cannot write in backend.log, no file exist, exited with error {}", xer)
    }
  }};
}
