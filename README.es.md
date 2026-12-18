<p align="center"><img src="assets/demo.gif" alt="ARA 2063 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2063 logo" width="120"></p>

# ARA 2063 — Longevity Futures Explainer

**Envejecimiento, años saludables y futuros del cuidado explicados con límites honestos — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2063/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 2063 explica los futuros de la longevidad en lenguaje simple: puntúa cuatro pilares de hábitos (sueño, movimiento, prevención, conexión) desde un perfil simple, te sitúa en un arco de etapas de la vida, muestra ganancias ilustrativas de escenarios (más actividad, sueño regular, dejar de fumar) con una amplia banda de incertidumbre y señala qué merece atención. Nunca predice cuánto vivirá nadie.

- Explicador de cuatro pilares con arco de etapas de la vida (18–100)
- Escenarios ilustrativos con banda explícita de incertidumbre de ±12
- Interfaz de arco de vida, trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión y gráfico generado por el código

## Interfaz

![ARA 2063](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. El servidor escucha solo en 127.0.0.1. (Rust, standard library only, no external crates)

```bash
./bin/ara2063 demo
./bin/ara2063 explain exemplo/profile.json
./bin/ara2063 grafico assets/grafico.svg
./bin/ara2063 serve   # http://127.0.0.1:20630
make check
```

## Demo determinista

```text
ARA 2063 - Longevity Futures Explainer (demo, 2026-12-18)
Illustrative explainer only - not medical advice or a lifespan prediction.
{"agente":"ara2063","score":73.2,"band":"strong_habits","stage":"midlife","age":52,"uncertainty":12,"not_medical_advice":true,"metrics":[{"key":"sleep","value":82.4,"pct":82.4,"display":"82"},{"key":"movement","value":86.7,"pct":86.7,"display":"87"},{"key":"prevention","value":57.5,"pct":57.5,"display":"58"},{"key":"connection","value":57.1,"pct":57.1,"display":"57"},{"key":"stage","value":41.5,"pct":41.5,"display":"41"},{"key":"uncertainty","value":12.0,"pct":12.0,"display":"12"}],"phases":[{"key":"stage_now","value":"midlife","display":"midlife"},{"key":"whatif_activity","value":1.5,"display":"+1.5"},{"key":"whatif_sleep","value":1.8,"display":"+1.8"}],"flags":["not_medical"]}
```

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara2063","porta":20630}`
- `GET /api/demo` → el resultado del perfil fijo de la demo
- `POST /api/explain` → el JSON de tu perfil; devuelve pilares, etapa, escenarios y alertas

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo, la validación, la API JSON y la interfaz trilingüe (paridad de claves EN/PT/ES y enlaces de los README).

## Privacidad

Todo corre en tu máquina: sin nube, sin telemetría, sin peticiones externas. Tus datos nunca salen de 127.0.0.1.

## Límites honestos

AVISO DE SALUD: esto es un explicador educativo, no consejo médico, diagnóstico, cribado ni predicción de esperanza de vida. Los pilares son fórmulas ilustrativas simples, no modelos clínicos de riesgo, y los escenarios no son promesas. Para cualquier tema de salud, habla con un profesional cualificado; para planificar cuidados, usa los servicios oficiales locales.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
