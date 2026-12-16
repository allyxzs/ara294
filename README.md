# ARA 294 · Tradução Comunitária

![Demo do ARA 294](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="Logo do ARA 294">

**Traduções colaborativas com revisão e glossário, sem sair da sua máquina.**

O ARA 294 organiza uma tradução comunitária por **segmentos** — cada um com
original, tradução, status (`pendente → traduzido → revisado → aprovado`),
tradutor e revisor — e confere o **glossário** combinado: se o original tem
"código de conduta", a tradução precisa trazer "código de conducta". Progresso,
fila de revisão, violações, alertas estruturais e uma pontuação de qualidade
saem na hora. Rust só com a biblioteca padrão, zero crates, `127.0.0.1:2940`.

![Print da interface](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## O que ele faz

- **Segmentos e revisão**: contagem por status, progresso, % de revisão e a
  fila de segmentos traduzidos aguardando revisor.
- **Glossário**: violações termo a termo (comparação sem caixa), penalizando a
  pontuação de qualidade em 5 pontos cada.
- **Alertas estruturais**: aprovado/revisado sem revisor, tradução idêntica ao
  original, tradução curta demais, pendente com tradução já escrita.
- **Privacidade**: nenhum texto sai da máquina; tokens aparecem mascarados.

> Ressalva honesta: ele confere consistência e processo, não julga a qualidade
> literária da tradução — isso continua sendo trabalho de quem revisa.

## Exemplo conferido (demo determinística)

```console
$ ./bin/ara294 demo
ARA 294 · Tradução Comunitária — Guia da comunidade — boas-vindas (pt → es)
Segmentos: 10 · pendentes 2 · traduzidos 3 · revisados 2 · aprovados 3
Progresso 80% · revisão 50% · pontuação de qualidade 47/100
Fila de revisão: s05, s06, s07
  ⚠ glossário: s05: termo 'código de conduta' deveria virar 'código de conducta' no glossário
  ⚠ glossário: s10: termo 'acolhida' deveria virar 'acogida' no glossário
Token do glossário (mascarado): gl****94
```

## Como rodar

Requer Rust (cargo), zero crates externas.

```bash
./bin/ara294 demo
./bin/ara294 analisar exemplo/traducao.json
./bin/ara294 grafico assets/grafico.svg
./bin/ara294 serve            # http://127.0.0.1:2940
make check                    # testes + diff do gráfico
```

## API JSON (local)

- `GET /api/health` → `{"ok":true,"agente":"ara294","porta":2940}`
- `GET /api/demo` → análise da demo
- `POST /api/analisar` → corpo no formato de `exemplo/traducao.json`

## Testes

`cargo test` — contagens, glossário, alertas, mascaramento, JSON inválido,
gráfico determinístico e servidor (health/demo/página/POST).

## Privacidade e licença

Local/privado por desenho: nenhum dado sai da máquina. Licença MIT —
Copyright (c) 2026 allyxzs.
