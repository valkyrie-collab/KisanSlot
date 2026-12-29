fn make_query(sqr: &[&str], tbl: &[&str], query_builder: &mut String) {
  let mut count: usize = 0;

  for &xsr in sqr {
    query_builder.push_str(xsr);
    query_builder.push(' ');

    if count >= tbl.len() { continue; }
    query_builder.push_str(tbl[count]);
    query_builder.push(' ');

    count += 1;
  }
  
  query_builder.pop();
}

pub fn query_generate(whos: &[&str], end_query: &str) -> Option<String> {
  let len: usize = end_query.len();
  let split_query: Vec<&str> = end_query.split("$t").collect();
  let tbl_len: usize = whos.iter().map(|msr| msr.len()).sum();
  let mut query_builder: String = String::with_capacity(len + tbl_len + 10);
  
  make_query(&split_query, whos, &mut query_builder);
  if query_builder.is_empty() { None } else { Some(query_builder) }
}
