//! Deterministic SVG chart of the demo pillars.
use crate::nucleo::{demo_profile,explain};
pub fn chart_svg()->String{
 let r=explain(&demo_profile()).unwrap();
 let bars=[("Sleep pillar",r.sleep),("Movement pillar",r.movement),
  ("Prevention pillar",r.prevention),("Connection pillar",r.connection)];
 let mut rows=String::new();
 for(i,(label,val)) in bars.iter().enumerate(){
  let y=70+i*64;let w=val*5.2;
  rows+=&format!("<text x=\"30\" y=\"{}\" fill=\"#eef1f8\" font-size=\"19\" font-family=\"sans-serif\">{label}</text>",y+22);
  rows+=&format!("<rect x=\"270\" y=\"{y}\" width=\"520\" height=\"30\" rx=\"15\" fill=\"#ffffff22\"/>");
  rows+=&format!("<rect x=\"270\" y=\"{y}\" width=\"{w:.1}\" height=\"30\" rx=\"15\" fill=\"#f472b6\"/>");
  rows+=&format!("<text x=\"{:.0}\" y=\"{}\" fill=\"#f472b6\" font-size=\"19\" font-family=\"sans-serif\">{val:.0}</text>",280.0+w,y+22);}
 format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 360\"><rect width=\"900\" height=\"360\" rx=\"24\" fill=\"#0a0d14\"/><text x=\"30\" y=\"42\" fill=\"#f472b6\" font-size=\"25\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 2063 - demo habit pillars (illustrative, not medical)</text>{rows}</svg>\n")}
