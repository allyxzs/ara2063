<p align="center"><img src="assets/demo.gif" alt="ARA 2063 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2063 logo" width="120"></p>

# ARA 2063 — Longevity Futures Explainer

**Envelhecimento, anos saudáveis e futuros do cuidado explicados com limites honestos — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2063/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 2063 explica futuros da longevidade em linguagem simples: pontua quatro pilares de hábitos (sono, movimento, prevenção, conexão) a partir de um perfil simples, situa você num arco de fases da vida, mostra ganhos ilustrativos de cenários (mais atividade, sono regular, parar de fumar) com faixa ampla de incerteza e sinaliza o que merece atenção. Ele nunca prevê quanto tempo alguém vai viver.

- Explicador de quatro pilares com arco de fases da vida (18–100)
- Cenários ilustrativos com faixa explícita de incerteza de ±12
- Interface de arco da vida, trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline e gráfico gerado pelo código

## Interface

![ARA 2063](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. O servidor escuta apenas em 127.0.0.1. (Rust, standard library only, no external crates)

```bash
./bin/ara2063 demo
./bin/ara2063 explain exemplo/profile.json
./bin/ara2063 grafico assets/grafico.svg
./bin/ara2063 serve   # http://127.0.0.1:20630
make check
```

## Demo determinística

```text
ARA 2063 - Longevity Futures Explainer (demo, 2026-12-18)
Illustrative explainer only - not medical advice or a lifespan prediction.
{"agente":"ara2063","score":73.2,"band":"strong_habits","stage":"midlife","age":52,"uncertainty":12,"not_medical_advice":true,"metrics":[{"key":"sleep","value":82.4,"pct":82.4,"display":"82"},{"key":"movement","value":86.7,"pct":86.7,"display":"87"},{"key":"prevention","value":57.5,"pct":57.5,"display":"58"},{"key":"connection","value":57.1,"pct":57.1,"display":"57"},{"key":"stage","value":41.5,"pct":41.5,"display":"41"},{"key":"uncertainty","value":12.0,"pct":12.0,"display":"12"}],"phases":[{"key":"stage_now","value":"midlife","display":"midlife"},{"key":"whatif_activity","value":1.5,"display":"+1.5"},{"key":"whatif_sleep","value":1.8,"display":"+1.8"}],"flags":["not_medical"]}
```

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara2063","porta":20630}`
- `GET /api/demo` → o resultado do perfil fixo da demo
- `POST /api/explain` → o JSON do seu perfil; retorna pilares, fase, cenários e alertas

## Testes

```bash
make check
```

Os testes cobrem o núcleo, a validação, a API JSON e a interface trilíngue (paridade de chaves EN/PT/ES e links dos READMEs).

## Privacidade

Tudo roda na sua máquina: sem nuvem, sem telemetria, sem requisições externas. Suas entradas nunca saem de 127.0.0.1.

## Limites honestos

AVISO DE SAÚDE: isto é um explicador educacional, não é conselho médico, diagnóstico, triagem nem previsão de expectativa de vida. Os pilares são fórmulas ilustrativas simples, não modelos clínicos de risco, e os cenários não são promessas. Para qualquer questão de saúde, fale com um profissional qualificado; para planejar cuidado, use os serviços oficiais locais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
