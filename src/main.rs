use ara2063::grafico::chart_svg;
use ara2063::json::parse_profile;
use ara2063::nucleo::{demo_profile,explain,to_json};
use ara2063::web::PAGE;
use std::io::{Read,Write};
use std::net::TcpListener;
fn respond(s:&mut std::net::TcpStream,code:&str,ctype:&str,body:&str){
 let _=write!(s,"HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());}
fn serve(){
 let listener=TcpListener::bind("127.0.0.1:20630").expect("bind 127.0.0.1:20630");
 println!("ARA 2063 Longevity Futures Explainer at http://127.0.0.1:20630");
 for stream in listener.incoming(){
  let mut stream=match stream{Ok(s)=>s,Err(_)=>continue};
  let mut raw:Vec<u8>=Vec::new();let mut buf=[0u8;8192];
  loop{let n=stream.read(&mut buf).unwrap_or(0);if n==0{break;}
   raw.extend_from_slice(&buf[..n]);
   let text=String::from_utf8_lossy(&raw);
   if let Some(pos)=text.find("\r\n\r\n"){
    let want:usize=text[..pos].lines()
     .find_map(|l|l.to_lowercase().strip_prefix("content-length:")
      .and_then(|v|v.trim().parse().ok())).unwrap_or(0);
    if raw.len()>=pos+4+want{break;}}
   if raw.len()>1_000_000{break;}}
  let req=String::from_utf8_lossy(&raw).to_string();
  let first=req.lines().next().unwrap_or("").to_string();
  let body=req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
  if first.starts_with("GET /api/health"){
   respond(&mut stream,"200 OK","application/json","{\"ok\":true,\"agente\":\"ara2063\",\"porta\":20630}");
  }else if first.starts_with("GET /api/demo"){
   let p=demo_profile();let r=explain(&p).unwrap();
   respond(&mut stream,"200 OK","application/json",&to_json(&r,&p));
  }else if first.starts_with("POST /api/explain"){
   match parse_profile(&body).and_then(|p|explain(&p).map(|r|(r,p))){
    Ok((r,p))=>respond(&mut stream,"200 OK","application/json",&to_json(&r,&p)),
    Err(e)=>respond(&mut stream,"400 Bad Request","application/json",
     &format!("{{\"error\":\"{}\"}}",e.replace('"',"'")))}
  }else if first.starts_with("GET / "){
   respond(&mut stream,"200 OK","text/html; charset=utf-8",PAGE);
  }else{
   respond(&mut stream,"404 Not Found","application/json","{\"error\":\"not found\"}");
  }}}
fn main(){
 let args:Vec<String>=std::env::args().skip(1).collect();
 let cmd=args.first().map(|s|s.as_str()).unwrap_or("--help");
 match cmd{
  "--version"=>println!("ara2063 1.0.0"),
  "demo"=>{let p=demo_profile();let r=explain(&p).unwrap();
   println!("ARA 2063 - Longevity Futures Explainer (demo, 2026-12-18)");
   println!("Illustrative explainer only - not medical advice or a lifespan prediction.");
   println!("{}",to_json(&r,&p));}
  "explain"=>{let path=args.get(1).expect("usage: ara2063 explain <file.json>");
   let text=std::fs::read_to_string(path).expect("read example file");
   let p=parse_profile(&text).unwrap_or_else(|e|{eprintln!("{e}");std::process::exit(2)});
   match explain(&p){Ok(r)=>println!("{}",to_json(&r,&p)),
    Err(e)=>{eprintln!("{e}");std::process::exit(2)}}}
  "grafico"=>{let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
   std::fs::write(out,chart_svg()).expect("write chart");println!("{out}");}
  "serve"=>serve(),
  _=>{println!("usage: ara2063 demo|explain <file.json>|grafico [out.svg]|serve|--version");
   if cmd!="--help"&&cmd!="-h"{std::process::exit(2);}}
 }}
