//! ARA 2063 core: longevity/healthspan explainer. Illustrative only, NOT medical advice.
#[derive(Clone,Debug)]
pub struct Profile{pub age:f64,pub sleep_hours:f64,pub activity_min_week:f64,
 pub strength_sessions:f64,pub checkups_per_year:f64,pub social_days:f64,pub smoking:bool}
#[derive(Clone,Debug)]
pub struct Result{pub score:f64,pub band:&'static str,pub stage:&'static str,
 pub sleep:f64,pub movement:f64,pub prevention:f64,pub connection:f64,
 pub whatif_activity:f64,pub whatif_sleep:f64,pub flags:Vec<&'static str>}
pub fn demo_profile()->Profile{Profile{age:52.0,sleep_hours:7.2,activity_min_week:140.0,
 strength_sessions:2.0,checkups_per_year:1.0,social_days:4.0,smoking:false}}
fn clamp(v:f64)->f64{v.max(0.0).min(100.0)}
fn check(name:&str,v:f64,lo:f64,hi:f64)->std::result::Result<f64,String>{
 if v.is_nan()||v<lo||v>hi{Err(format!("{name} must be between {lo} and {hi}"))}else{Ok(v)}}
fn pillars(p:&Profile)->(f64,f64,f64,f64){
 let sleep=clamp(100.0-(p.sleep_hours-8.0).abs()*22.0);
 let movement=clamp(p.activity_min_week/150.0*75.0+p.strength_sessions.min(3.0)/3.0*25.0);
 let mut prevention=35.0+p.checkups_per_year.min(2.0)/2.0*45.0;
 if p.smoking{prevention-=45.0;}
 let connection=clamp(p.social_days/7.0*100.0);
 (sleep,movement,clamp(prevention),connection)}
fn index(p:&Profile)->f64{let(s,m,pr,c)=pillars(p);0.28*s+0.30*m+0.24*pr+0.18*c}
pub fn explain(p:&Profile)->std::result::Result<Result,String>{
 check("age",p.age,18.0,100.0)?;check("sleep_hours",p.sleep_hours,0.0,12.0)?;
 check("activity_min_week",p.activity_min_week,0.0,600.0)?;
 check("strength_sessions",p.strength_sessions,0.0,7.0)?;
 check("checkups_per_year",p.checkups_per_year,0.0,4.0)?;
 check("social_days",p.social_days,0.0,7.0)?;
 let(sleep,movement,prevention,connection)=pillars(p);
 let score=(index(p)*10.0).round()/10.0;
 let band=if score>=72.0{"strong_habits"}else if score>=48.0{"building"}else{"needs_attention"};
 let stage=if p.age<40.0{"early_adult"}else if p.age<60.0{"midlife"}
   else if p.age<80.0{"later_life"}else{"advanced"};
 let mut pa=p.clone();if pa.activity_min_week<150.0{pa.activity_min_week=150.0;}
 let mut ps=p.clone();if ps.sleep_hours<7.5{ps.sleep_hours=7.5;}
 let mut flags=vec![];
 if p.sleep_hours<6.5{flags.push("sleep_short");}
 if p.activity_min_week<75.0{flags.push("inactive");}
 if p.smoking{flags.push("smoking");}
 if p.social_days<2.0{flags.push("isolated");}
 if p.checkups_per_year<1.0{flags.push("no_checkups");}
 flags.push("not_medical");
 Ok(Result{score,band,stage,sleep,movement,prevention,connection,
  whatif_activity:((index(&pa)-index(p))*10.0).round()/10.0,
  whatif_sleep:((index(&ps)-index(p))*10.0).round()/10.0,flags})}
pub fn to_json(r:&Result,p:&Profile)->String{
 let metrics=[("sleep",r.sleep),("movement",r.movement),("prevention",r.prevention),
  ("connection",r.connection),("stage",(p.age-18.0)/82.0*100.0),("uncertainty",12.0)];
 let m:Vec<String>=metrics.iter().map(|(k,v)|format!(
  "{{\"key\":\"{k}\",\"value\":{v:.1},\"pct\":{:.1},\"display\":\"{v:.0}\"}}",v.min(100.0))).collect();
 let flags:Vec<String>=r.flags.iter().map(|f|format!("\"{f}\"")).collect();
 format!("{{\"agente\":\"ara2063\",\"score\":{:.1},\"band\":\"{}\",\"stage\":\"{}\",\"age\":{:.0},\"uncertainty\":12,\"not_medical_advice\":true,\"metrics\":[{}],\"phases\":[{{\"key\":\"stage_now\",\"value\":\"{}\",\"display\":\"{}\"}},{{\"key\":\"whatif_activity\",\"value\":{:.1},\"display\":\"+{:.1}\"}},{{\"key\":\"whatif_sleep\",\"value\":{:.1},\"display\":\"+{:.1}\"}}],\"flags\":[{}]}}",
  r.score,r.band,r.stage,p.age,m.join(","),r.stage,r.stage,
  r.whatif_activity,r.whatif_activity,r.whatif_sleep,r.whatif_sleep,flags.join(","))}
