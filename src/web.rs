pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2063 — Longevity Futures Explainer</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:#0a0d14;color:#eef1f8;min-height:100vh}
body::before{content:'';position:fixed;inset:0;background:radial-gradient(900px 500px at 85% -10%,#f472b633,transparent 60%),radial-gradient(700px 420px at -10% 110%,#2563eb26,transparent 60%);pointer-events:none}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px;position:relative}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.badge{background:#f472b6;color:#11131c;font-weight:800;border-radius:999px;padding:6px 14px;font-size:14px}
h1{font-size:clamp(24px,4vw,38px);margin:0;line-height:1.1}
.sub{color:#aab3c8;margin:6px 0 0;max-width:640px}
.langs{display:flex;gap:6px;background:#ffffff14;border:1px solid #ffffff22;border-radius:999px;padding:4px}
.langs button{border:0;background:transparent;color:#cfd6e8;padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f472b6;color:#11131c}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr));gap:18px;margin-top:22px}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:22px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 40px #0006}
.card h2{margin:0 0 14px;font-size:18px}
.hero{display:flex;align-items:center;justify-content:center;min-height:230px}
label{display:block;font-size:13px;color:#aab3c8;margin:12px 0 5px}
input,select{width:100%;background:#0d111c;border:1px solid #ffffff2a;color:#eef1f8;border-radius:12px;padding:10px 12px;font-size:15px}
.row{display:flex;flex-wrap:wrap;gap:10px;margin-top:18px}
.btn{border:0;border-radius:999px;padding:11px 20px;font-weight:800;cursor:pointer;background:#f472b6;color:#11131c}
.btn.ghost{background:#ffffff14;color:#eef1f8;border:1px solid #ffffff2a}
.score{font-size:64px;font-weight:900;line-height:1;color:#f472b6}
.band{display:inline-block;margin-top:8px;padding:5px 13px;border-radius:999px;background:#f472b626;border:1px solid #f472b666;font-weight:700}
.metric{margin:13px 0} .metric .top{display:flex;justify-content:space-between;gap:10px;flex-wrap:wrap;font-size:14px}
.bar{height:9px;background:#ffffff17;border-radius:99px;overflow:hidden;margin-top:5px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#f472b6,#7dd3fc);border-radius:99px;transition:width .5s}
.flag{background:#f59e0b1f;border:1px solid #f59e0b55;border-radius:14px;padding:10px 13px;margin:8px 0;font-size:14px}
.phase{display:flex;justify-content:space-between;gap:10px;flex-wrap:wrap;padding:9px 0;border-bottom:1px dashed #ffffff22;font-size:14px}
.limits{color:#fbbf24;font-size:14px;line-height:1.55}
footer{color:#7c869e;font-size:13px;margin-top:26px;text-align:center}
.err{color:#f87171;font-weight:700}

</style></head><body><div class="wrap">
<header><div class="brand"><span class="badge">ARA 2063</span><div>
<h1 data-i="title"></h1><p class="sub" data-i="subtitle"></p></div></div>
<nav class="langs" aria-label="language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card hero"><svg viewBox="0 0 420 260" width="100%" role="img" aria-label="lifespan arc stages">
<defs><linearGradient id="arcg" x1="0" x2="1"><stop offset="0" stop-color="#7dd3fc"/><stop offset=".55" stop-color="#f472b6"/><stop offset="1" stop-color="#fbbf24"/></linearGradient></defs>
<path d="M36 216a174 150 0 0 1 348 0" fill="none" stroke="url(#arcg)" stroke-width="10" stroke-linecap="round"/>
<circle cx="52" cy="196" r="13" fill="#7dd3fc"/><circle cx="128" cy="104" r="13" fill="#a78bfa"/>
<circle cx="210" cy="68" r="15" fill="#f472b6"/><circle cx="292" cy="104" r="13" fill="#fb923c"/>
<circle cx="368" cy="196" r="13" fill="#fbbf24"/>
<line x1="20" y1="224" x2="400" y2="224" stroke="#8a93a8" stroke-width="5" stroke-linecap="round"/>
<text x="210" y="160" text-anchor="middle" fill="#eef1f8" font-size="21" font-family="sans-serif">18 ——— 100</text></svg></section>
<section class="card"><h2 data-i="inputTitle"></h2><div id="fields"></div>
<div class="row"><button class="btn" id="run" data-i="run"></button>
<button class="btn ghost" id="demo" data-i="demo"></button></div>
<p class="err" id="err"></p></section>
<section class="card"><h2 data-i="resultTitle"></h2>
<div class="score" id="score">–</div><span class="band" id="band"></span>
<div id="metrics"></div><h2 style="margin-top:20px" data-i="phasesTitle"></h2><div id="phases"></div>
<h2 style="margin-top:20px" data-i="flagsTitle"></h2><div id="flags"></div></section>
<section class="card"><h2 data-i="limitsTitle"></h2><p class="limits" data-i="limits"></p>
<p class="sub" data-i="privacy"></p></section>
</div><footer data-i="footer"></footer></div>
<script>
const I18N={"en": {"title": "Longevity Futures Explainer", "subtitle": "Aging, healthspan and care futures — explained, with honest limits.", "inputTitle": "Your habit profile", "run": "Explain my pillars", "demo": "Load demo", "resultTitle": "Habit pillars index", "phasesTitle": "Life-stage arc & what-ifs", "flagsTitle": "Worth attention", "limitsTitle": "Honest limits — read this", "noFlags": "No pillar flagged. Keep the routine and re-check with a clinician.", "error": "Error", "limits": "Educational explainer only: not medical advice, diagnosis or a life-expectancy prediction. Scores are illustrative formulas with wide uncertainty. Talk to a qualified clinician about your health.", "privacy": "Local only: your profile never leaves 127.0.0.1. No cloud, no telemetry.", "footer": "ARA 2063 · local-first · 127.0.0.1:20630", "f_age": "Age (years)", "f_sleep_hours": "Sleep (hours/night)", "f_activity_min_week": "Activity (min/week)", "f_strength_sessions": "Strength sessions/week", "f_checkups_per_year": "Check-ups/year", "f_social_days": "Social days/week", "f_smoking": "Do you smoke?", "opt_false": "No", "opt_true": "Yes", "band_needs_attention": "Needs attention", "band_building": "Building habits", "band_strong_habits": "Strong habits", "m_sleep": "Sleep pillar", "m_movement": "Movement pillar", "m_prevention": "Prevention pillar", "m_connection": "Connection pillar", "m_stage": "Life stage position", "m_uncertainty": "Uncertainty band (±)", "p_stage_now": "Current life stage", "p_whatif_activity": "What-if: 150 min/week activity", "p_whatif_sleep": "What-if: 7.5 h sleep", "flag_sleep_short": "Short sleep: under 6.5 h/night is linked to worse healthspan in population studies.", "flag_inactive": "Low activity: under 75 min/week — guidelines suggest building toward 150.", "flag_smoking": "Smoking is the single biggest modifiable risk here; quitting help exists.", "flag_isolated": "Few social days: connection protects cognition and mood as we age.", "flag_no_checkups": "No check-ups: screening and vaccines are part of prevention.", "flag_not_medical": "Reminder: illustrative explainer, not medical advice or a lifespan prediction."}, "pt": {"title": "Explicador de Futuros da Longevidade", "subtitle": "Envelhecimento, anos saudáveis e futuros do cuidado — explicados, com limites honestos.", "inputTitle": "Seu perfil de hábitos", "run": "Explicar meus pilares", "demo": "Carregar demo", "resultTitle": "Índice dos pilares de hábitos", "phasesTitle": "Arco da vida e cenários", "flagsTitle": "Merece atenção", "limitsTitle": "Limites honestos — leia isto", "noFlags": "Nenhum pilar sinalizado. Mantenha a rotina e confira com um profissional de saúde.", "error": "Erro", "limits": "Explicador educacional apenas: não é conselho médico, diagnóstico nem previsão de expectativa de vida. Os placares são fórmulas ilustrativas com incerteza ampla. Fale com um profissional qualificado sobre sua saúde.", "privacy": "Só local: seu perfil nunca sai de 127.0.0.1. Sem nuvem, sem telemetria.", "footer": "ARA 2063 · local-first · 127.0.0.1:20630", "f_age": "Idade (anos)", "f_sleep_hours": "Sono (horas/noite)", "f_activity_min_week": "Atividade (min/semana)", "f_strength_sessions": "Sessões de força/semana", "f_checkups_per_year": "Check-ups/ano", "f_social_days": "Dias sociais/semana", "f_smoking": "Você fuma?", "opt_false": "Não", "opt_true": "Sim", "band_needs_attention": "Precisa de atenção", "band_building": "Construindo hábitos", "band_strong_habits": "Hábitos fortes", "m_sleep": "Pilar do sono", "m_movement": "Pilar do movimento", "m_prevention": "Pilar da prevenção", "m_connection": "Pilar da conexão", "m_stage": "Posição no arco da vida", "m_uncertainty": "Faixa de incerteza (±)", "p_stage_now": "Fase atual da vida", "p_whatif_activity": "Cenário: 150 min/semana de atividade", "p_whatif_sleep": "Cenário: 7,5 h de sono", "flag_sleep_short": "Sono curto: menos de 6,5 h/noite está ligado a menos anos saudáveis em estudos populacionais.", "flag_inactive": "Pouca atividade: menos de 75 min/semana — diretrizes sugerem avançar rumo a 150.", "flag_smoking": "Fumar é o maior risco modificável aqui; existe ajuda para parar.", "flag_isolated": "Poucos dias sociais: conexão protege cognição e humor ao envelhecer.", "flag_no_checkups": "Sem check-ups: rastreios e vacinas fazem parte da prevenção.", "flag_not_medical": "Lembrete: explicador ilustrativo, não é conselho médico nem previsão de vida."}, "es": {"title": "Explicador de Futuros de la Longevidad", "subtitle": "Envejecimiento, años saludables y futuros del cuidado — explicados, con límites honestos.", "inputTitle": "Tu perfil de hábitos", "run": "Explicar mis pilares", "demo": "Cargar demo", "resultTitle": "Índice de pilares de hábitos", "phasesTitle": "Arco de vida y escenarios", "flagsTitle": "Merece atención", "limitsTitle": "Límites honestos — lee esto", "noFlags": "Ningún pilar señalado. Mantén la rutina y consúltalo con un profesional de salud.", "error": "Error", "limits": "Explicador educativo solamente: no es consejo médico, diagnóstico ni predicción de esperanza de vida. Las puntuaciones son fórmulas ilustrativas con amplia incertidumbre. Habla con un profesional cualificado sobre tu salud.", "privacy": "Solo local: tu perfil nunca sale de 127.0.0.1. Sin nube, sin telemetría.", "footer": "ARA 2063 · local-first · 127.0.0.1:20630", "f_age": "Edad (años)", "f_sleep_hours": "Sueño (horas/noche)", "f_activity_min_week": "Actividad (min/semana)", "f_strength_sessions": "Sesiones de fuerza/semana", "f_checkups_per_year": "Revisiones/año", "f_social_days": "Días sociales/semana", "f_smoking": "¿Fumas?", "opt_false": "No", "opt_true": "Sí", "band_needs_attention": "Necesita atención", "band_building": "Construyendo hábitos", "band_strong_habits": "Hábitos fuertes", "m_sleep": "Pilar del sueño", "m_movement": "Pilar del movimiento", "m_prevention": "Pilar de la prevención", "m_connection": "Pilar de la conexión", "m_stage": "Posición en el arco de vida", "m_uncertainty": "Banda de incertidumbre (±)", "p_stage_now": "Etapa actual de la vida", "p_whatif_activity": "Escenario: 150 min/semana de actividad", "p_whatif_sleep": "Escenario: 7,5 h de sueño", "flag_sleep_short": "Sueño corto: menos de 6,5 h/noche se asocia a menos años saludables en estudios poblacionales.", "flag_inactive": "Poca actividad: menos de 75 min/semana — las guías sugieren avanzar hacia 150.", "flag_smoking": "Fumar es el mayor riesgo modificable aquí; existe ayuda para dejarlo.", "flag_isolated": "Pocos días sociales: la conexión protege cognición y ánimo al envejecer.", "flag_no_checkups": "Sin revisiones: cribados y vacunas forman parte de la prevención.", "flag_not_medical": "Recordatorio: explicador ilustrativo, no consejo médico ni predicción de vida."}};
const FIELDS=[{"id": "age", "min": 18, "max": 100, "step": 1}, {"id": "sleep_hours", "min": 0, "max": 12, "step": 0.1}, {"id": "activity_min_week", "min": 0, "max": 600, "step": 5}, {"id": "strength_sessions", "min": 0, "max": 7, "step": 1}, {"id": "checkups_per_year", "min": 0, "max": 4, "step": 1}, {"id": "social_days", "min": 0, "max": 7, "step": 1}, {"id": "smoking", "options": ["false", "true"]}];
const EXAMPLE={"age": 52, "sleep_hours": 7.2, "activity_min_week": 140, "strength_sessions": 2, "checkups_per_year": 1, "social_days": 4, "smoking": "false"};
let lang=localStorage.getItem('ara2063-lang')||'en';
if(!I18N[lang])lang='en';
let last=null;
const t=k=>(I18N[lang]&&I18N[lang][k])||I18N.en[k]||k;
function buildFields(){
  const box=document.getElementById('fields');box.innerHTML='';
  FIELDS.forEach(f=>{
    const l=document.createElement('label');l.textContent=t('f_'+f.id);l.htmlFor='in_'+f.id;box.appendChild(l);
    let el;
    if(f.options){el=document.createElement('select');f.options.forEach(o=>{const op=document.createElement('option');op.value=o;op.textContent=t('opt_'+o);el.appendChild(op);});}
    else{el=document.createElement('input');el.type='number';el.min=f.min;el.max=f.max;el.step=f.step;}
    el.id='in_'+f.id;el.value=EXAMPLE[f.id];box.appendChild(el);
  });
}
function render(){
  document.documentElement.lang=lang==='pt'?'pt-BR':lang;
  document.querySelectorAll('[data-i]').forEach(e=>e.textContent=t(e.dataset.i));
  document.querySelectorAll('.langs button').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));
  const vals={};FIELDS.forEach(f=>{const e=document.getElementById('in_'+f.id);if(e)vals[f.id]=e.value;});
  buildFields();
  FIELDS.forEach(f=>{if(vals[f.id]!==undefined)document.getElementById('in_'+f.id).value=vals[f.id];});
  if(last)show(last);
}
function show(r){
  last=r;
  document.getElementById('score').textContent=Math.round(r.score);
  document.getElementById('band').textContent=t('band_'+r.band);
  document.getElementById('metrics').innerHTML=r.metrics.map(m=>
    `<div class="metric"><div class="top"><span>${t('m_'+m.key)}</span><b>${m.display}</b></div>`+
    `<div class="bar"><i style="width:${Math.max(0,Math.min(100,m.pct))}%"></i></div></div>`).join('');
  document.getElementById('phases').innerHTML=r.phases.map(p=>
    `<div class="phase"><span>${t('p_'+p.key)}</span><b>${p.display}</b></div>`).join('');
  document.getElementById('flags').innerHTML=r.flags.length?
    r.flags.map(f=>`<div class="flag">${t('flag_'+f)}</div>`).join(''):
    `<div class="flag">${t('noFlags')}</div>`;
}
async function post(path,body){
  document.getElementById('err').textContent='';
  try{const res=await fetch(path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  const data=await res.json();if(!res.ok)throw new Error(data.error||res.status);show(data);}
  catch(e){document.getElementById('err').textContent=t('error')+': '+e.message;}
}
document.getElementById('run').onclick=()=>{
  const body={};
  FIELDS.forEach(f=>{const v=document.getElementById('in_'+f.id).value;
    body[f.id]=f.options?(v==='true'?true:v==='false'?false:v):Number(v);});
  post('/api/explain',body);
};
document.getElementById('demo').onclick=async()=>{
  const res=await fetch('/api/demo');show(await res.json());
};
document.querySelectorAll('.langs button').forEach(b=>b.onclick=()=>{
  lang=b.dataset.lang;localStorage.setItem('ara2063-lang',lang);render();
});
render();
fetch('/api/demo').then(r=>r.json()).then(show).catch(()=>{});
</script></body></html>
"##;
