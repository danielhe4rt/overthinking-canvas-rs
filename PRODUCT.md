# overthinking-canvas

> Eu peço um canvas pro agente. Ele manda um JSON. Eu abro o navegador e o canvas tá lá, com tudo que mudou gravado. Sem subir servidor, sem lembrar comando, sem pensar em infra.

---

## 1. O problema

Hoje cada canvas que eu uso (stand-up, kickoff, estudo, relatório) é um HTML montado na unha pelo agente. Funciona, mas:

- **Demora.** Cada canvas começa do zero.
- **O visual muda.** Um sai bonito, o outro sai "blueprint" e fica horrível.
- **O conteúdo fica raso.** O agente resume o resumo em vez de ir na fonte.
- **O layout quebra.** Visão geral minúscula, rótulo cortado, quadro em cima de quadro.
- **É arquivo solto.** Não tenho histórico, não sei o que mudou entre uma versão e outra e não tenho onde perguntar "de onde saiu isso?" em cima do item que me gerou a dúvida.

Se liga: o problema não é gerar HTML. É que **não existe um lugar** onde os canvases moram, são validados e guardam a história deles.

---

## 2. Pra quem

Pra mim. Um usuário, uma máquina, `localhost`.

Quem gera o conteúdo é o agente (Claude Code), pela skill `canvas`. Quem lê, navega e pergunta sou eu.

---

## 3. A ideia

A skill só entrega **um JSON**. Todo o resto mora num **daemon**: um binário Rust só, com o servidor HTTP, o app Inertia e um MCP local. Ele liga junto com o PC e fica lá, esperando.

```text
  ┌──────────────┐   canvas.json    ┌───────────────────────────────────────┐
  │  agente      │ ───────────────► │  overthinking-canvas (binário Rust)   │
  │  skill canvas│   MCP ou HTTP    │                                       │
  │              │ ◄─────────────── │   valida ──► grava versão ──► serve    │
  └──────────────┘   ok ou erros    │                                       │
                                    │   ┌──────────┐  ┌─────────────────┐   │
                                    │   │ MCP local│  │ app Inertia     │   │
                                    │   └──────────┘  │ lista · viewer  │   │
                                    │                 │ histórico       │   │
                                    │                 └────────┬────────┘   │
                                    └──────────────────────────┼────────────┘
                                                               │ localhost
                                                         ┌─────▼─────┐
                                                         │    eu     │
                                                         └───────────┘
```

---

## 4. O que ele faz

1. **Recebe e valida.** O agente manda o JSON pelo MCP ou por HTTP. Se o JSON não bate com o schema, o agente recebe o erro na hora, com o caminho do campo, e corrige sozinho.
2. **Mostra.** O viewer do canvas é uma página do próprio app Inertia: o mesmo visual do kickoff openi4devs (papel com pontos, quadros com faixa colorida, pan, zoom, tour, minimapa).
3. **Pergunta no item.** Eu clico num item (um quadro, um bloco, uma action, uma linha da timeline) e escrevo a dúvida ali. A pergunta fica **presa naquele item**, com a versão do canvas em que eu perguntei. Assim, quando o agente pegar a pergunta depois, ele sabe EXATAMENTE do que eu tô falando.
4. **Grava TUDO.** Cada versão do JSON fica guardada. Cada pergunta, cada resposta e cada mudança que veio delas também.
5. **Consulta rápido.** Lista de canvases com busca e filtro (tipo, projeto, tag, pessoa). Em cada canvas, o histórico de versões e as perguntas por item, sem caçar arquivo em pasta.
6. **Fala com o agente.** O MCP local expõe o básico: validar, criar ou atualizar um canvas, ler, listar, ver as perguntas abertas (com o item e o contexto dele) e responder.
7. **Exporta.** Qualquer versão sai como um HTML estático autocontido, pra publicar no claude.ai ou mandar pra alguém.
8. **Liga sozinho.** Sobe com o PC como serviço de usuário. Nada de Postgres, Redis ou "roda isso antes".

---

## 5. Como eu uso

```text
  EU                                   SISTEMA
   │                                      │
   │  "monta um canvas do stand-up"       │
   │ ───────────────────────────────────► │  agente: skill canvas
   │                                      │  MCP: validate(canvas.json)
   │                                      │  erro em frames[3].blocks[1] ✗
   │                                      │  agente corrige, manda de novo ✓
   │                                      │  daemon: grava versão 1
   │                                      │
   │   "http://localhost:XXXX/c/..."      │
   │ ◄─────────────────────────────────── │
   │                                      │
   │  clico na action "SCO-112"           │
   │  "por que isso ficou sem dono?"      │
   │ ───────────────────────────────────► │  daemon: grava a pergunta
   │                                      │  item: frame=acoes, block=actions[2]
   │                                      │  versão: 1 · status: aberta
   │                                      │
   │  "responde minhas dúvidas"           │
   │ ───────────────────────────────────► │  MCP: perguntas abertas + item
   │                                      │  agente vai na fonte (transcript,
   │                                      │  Linear, código) e responde
   │                                      │  se mudou o canvas: grava versão 2
   │                                      │
   │   ┌──────────────────────────────┐   │
   │   │ SCO-112 · 1 pergunta         │   │
   │   │  eu: por que ficou sem dono? │   │
   │   │  agente: no minuto 14 o ...  │   │
   │   │  respondida na v2            │   │
   │   └──────────────────────────────┘   │
```

---

## 6. O que ele NÃO é

- **Não é multiusuário.** Sem login, sem conta, sem permissão.
- **Não é nuvem.** Roda em `localhost`. O conteúdo de cliente não sai da minha máquina.
- **Não é um Miro.** O agente monta o canvas; eu leio, navego e pergunto. Arrastar quadro é detalhe, não é o produto.
- **Não é um chat.** A pergunta não vira conversa solta: ela mora no item e volta respondida ali.
- **Não depende de infra externa.** Se precisar de banco, é um arquivo local que vem junto.

---

## 7. Como eu sei que deu certo

- Ligo o PC, peço um canvas e abro o link. Não fiz NADA antes.
- O agente nunca me entrega um canvas inválido: o erro volta pra ele, não pra mim.
- Todo canvas novo tem o mesmo visual e o layout não quebra.
- Acho qualquer versão ou pergunta antiga em poucos segundos.
- Toda pergunta que eu faço chega no agente com o item e a versão, sem eu precisar explicar de novo.

---

## 8. Decisões

- **Mudança proposta = pergunta presa no item clicado.** É o que me dá contexto depois.
- **O HTML estático continua**, só que como export. O viewer de verdade é o Inertia.

---

## 9. Perguntas em aberto

- **Item que sumiu.** Se a versão nova remove o item onde eu perguntei, a pergunta continua visível na versão antiga e numa lista do canvas. Isso basta?
- **Endereço fixo.** Qual porta e qual nome local (`localhost:XXXX`, `canvas.test`)?
