use ara2063::grafico::chart_svg;
use ara2063::json::parse_profile;
use ara2063::nucleo::{demo_profile,explain,to_json};
use ara2063::web::PAGE;
#[test] fn demo_deterministic(){
 let p=demo_profile();let a=to_json(&explain(&p).unwrap(),&p);
 let b=to_json(&explain(&p).unwrap(),&p);assert_eq!(a,b);
 assert!(a.contains("\"not_medical_advice\":true"));}
#[test] fn pillars_and_stage(){
 let r=explain(&demo_profile()).unwrap();
 assert_eq!(r.stage,"midlife");assert!(r.score>60.0&&r.score<95.0);
 assert!(r.flags.contains(&"not_medical"));}
#[test] fn smoking_hurts_prevention(){
 let mut p=demo_profile();let before=explain(&p).unwrap().prevention;
 p.smoking=true;let r=explain(&p).unwrap();
 assert!(r.prevention<before);assert!(r.flags.contains(&"smoking"));}
#[test] fn whatifs_nonnegative(){
 let mut p=demo_profile();p.activity_min_week=30.0;p.sleep_hours=5.5;
 let r=explain(&p).unwrap();
 assert!(r.whatif_activity>0.0);assert!(r.whatif_sleep>0.0);
 assert!(r.flags.contains(&"inactive"));assert!(r.flags.contains(&"sleep_short"));}
#[test] fn validation(){
 let mut p=demo_profile();p.age=10.0;assert!(explain(&p).is_err());
 p=demo_profile();p.sleep_hours=20.0;assert!(explain(&p).is_err());}
#[test] fn parse_json_profile(){
 let p=parse_profile(r#"{"age":70,"sleep_hours":6.5,"activity_min_week":90,"strength_sessions":1,"checkups_per_year":2,"social_days":3,"smoking":true}"#).unwrap();
 assert_eq!(explain(&p).unwrap().stage,"later_life");}
#[test] fn grafico_deterministic(){
 assert_eq!(chart_svg(),chart_svg());assert!(chart_svg().contains("ARA 2063"));}
#[test] fn i18n_three_languages(){
 for lang in ["\"en\":","\"pt\":","\"es\":"]{assert!(PAGE.contains(lang),"{lang}");}
 for key in ["\"noFlags\":","\"run\":","\"limits\":","\"flag_not_medical\":"]{
  assert_eq!(PAGE.matches(key).count(),3,"key {key} in 3 languages");}
 assert!(PAGE.contains("localStorage"));assert!(PAGE.contains("data-lang=\"pt\""));}
#[test] fn readmes_link_each_other(){
 for f in ["README.md","README.pt-BR.md","README.es.md"]{
  let txt=std::fs::read_to_string(f).unwrap();
  for other in ["README.md","README.pt-BR.md","README.es.md"]{
   assert!(txt.contains(other),"{f} links {other}");}}}
