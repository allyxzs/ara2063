//! Minimal JSON field extraction (no external crates).
use crate::nucleo::Profile;
fn rest<'a>(obj:&'a str,key:&str)->Option<&'a str>{
 let pat=format!("\"{key}\"");let i=obj.find(&pat)?+pat.len();
 obj[i..].trim_start().strip_prefix(':').map(|s|s.trim_start())}
fn num(obj:&str,key:&str)->Option<f64>{
 let r=rest(obj,key)?;let mut end=0;
 for(j,c) in r.char_indices(){
  if c.is_ascii_digit()||c=='.'||c=='-'||c=='e'||c=='E'||c=='+'{end=j+c.len_utf8();}else{break;}}
 r[..end].parse().ok()}
fn boolean(obj:&str,key:&str)->Option<bool>{
 let r=rest(obj,key)?;
 if r.starts_with("true"){Some(true)}else if r.starts_with("false"){Some(false)}
 else if r.starts_with("\"true\""){Some(true)}else if r.starts_with("\"false\""){Some(false)}
 else{None}}
pub fn parse_profile(input:&str)->Result<Profile,String>{
 let g=|k:&str|num(input,k).ok_or_else(||format!("missing {k}"));
 Ok(Profile{age:g("age")?,sleep_hours:g("sleep_hours")?,
  activity_min_week:g("activity_min_week")?,strength_sessions:g("strength_sessions")?,
  checkups_per_year:g("checkups_per_year")?,social_days:g("social_days")?,
  smoking:boolean(input,"smoking").unwrap_or(false)})}
