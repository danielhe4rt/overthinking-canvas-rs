# Receita: reunião, stand-up, call

Uma reunião vira canvas quando o canvas responde três coisas: o que mudou, quem deve o quê até quando, e o que ficou sem resposta. A pauta não interessa; a tese, sim.

---

## Material

- **Transcript bruto** em `sources/transcript.txt`. Formato `meet` (padrão): uma linha só com `HH:MM:SS` abre o bloco, e as linhas seguintes são `Nome: fala`. Outro formato: converta pra `json` (`[{ "t": "HH:MM:SS", "lines": [["<id>", "fala"]] }]`) em `sources/transcript.json`, com `format: "json"`, os ids de `people` como falante e o trecho pessoal já tirado do arquivo.
- **`people[id].aliases`** com os nomes exatamente como aparecem no transcript ("Ana Souza"), pra fala virar a pessoa certa.
- **`redact`** em toda conversa pessoal (saudação longa, saúde, família, vida fora do trabalho). Cada regra age dentro de **um** bloco `HH:MM:SS`: `from` é um pedaço da fala da primeira linha a esconder, `to` um pedaço da última, `note` diz o que saiu (`"[saudações e conversa pessoal omitidas]"`). Conversa que atravessa blocos leva uma regra por bloco. O `canvas_validate` avisa quando não acha o trecho.
- **Notas automáticas** da reunião, se existirem: só pra auditar (`method.md`, seção 6).
- **O que a reunião citou:** issues, PRs, docs, código. Abra cada um (`method.md`, seção 2).

## O que extrair

| O quê | Como reconhecer | Onde vai |
| --- | --- | --- |
| decisão | aceite explícito; registre as palavras ("Totally agreeing" é forte, um "Yeah" é fraco) | `list` style `numbered` |
| acordo de trabalho | regra de como o time vai trabalhar | `list` style `squares` |
| proposta | alguém sugeriu, ninguém aceitou | `list` style `open` |
| adiado | "depois", "não agora", "next cycle" | `chips` |
| ação | "I'll", "can you", "vou", "fica comigo"; dono e prazo como foram ditos | `actions` (um por canvas) |
| ação sem dono | algo que precisa acontecer e ninguém pegou | `actions` com owner `none`: costuma ser o achado mais importante |
| pergunta aberta | ninguém respondeu, ou "a gente vê amanhã" | `stickies` numbered `Q`, com `pick` e `foot: "destrava: ..."` |
| contradição | a mesma pessoa diz duas coisas em horários diferentes | `risks` com os dois refs |
| fala que define o assunto | literal, curta, na língua original | `quotes` |

Prazo dito vira data absoluta ("amanhã" numa reunião de 01/12 vira `02/12`). `deadline: true` marca prazo de fora (cliente, evento).

## Quadros típicos

Escolha pelo que aconteceu; um stand-up curto cabe em 6 a 8 quadros. Na ordem de leitura:

| Quadro | Pergunta que responde | Blocos |
| --- | --- | --- |
| Resumo | qual é a tese? | `hero`: título com `==destaque==`, chips (data, duração, pessoas, projeto, "status lido às HH:MM"), 3 a 5 pontos, `counters` até os prazos |
| O próximo evento de fora | o que chega e o que não chega até lá? | `columns`: `list` checks (funciona hoje / não chega), `callout` red pra pergunta sem dono, `message` pronto |
| Fila de decisões | o que espera quem? | `stickies` agrupados por urgência ("esta semana", "pode esperar"), com `pick` |
| Caminho crítico | o que destrava o quê? | `svg` com a linha de prazo, mais `cards` (forças, recomendação, bloqueios) |
| Linha do tempo | o que acontece quando? | `timeline` com `ranges` (ciclo, projeto) e `big` nos marcos |
| Actionables | quem faz o quê até quando? | `actions` com `owners`, `due` e refs de horário |
| Decisões | o que ficou decidido, acordado, proposto e adiado? | `list` numbered, squares e open, mais `chips` |
| Números | qual dado muda a conversa? | `stats` ou `bars`, mais `callout` |
| Tracker × repositório | o estado bate com o que foi dito? | `table` com status e coluna Δ, mais `risks` com label `Δ` |
| Riscos | o que pode dar errado e como desarmar? | `risks` com `cols: 2` e `defuse` |
| Mural de frases | o que define a semana? | `quotes` com owner e refs |
| Auditoria das notas | as notas automáticas acertaram? | `table` (`method.md`, seção 6) |
| Extração cega e glossário | uma leitura independente bate? | `risks` com labels, mais `chips` das correções |
| Mensagem | qual é o próximo texto a mandar? | `message`, e o quadro com `badge: "não enviada"` |
| Quem é quem | quem é cada um? | `people`, com `minor: true` pra cliente e terceiro |

## Layout de partida

Um stand-up de 15 quadros ficou bom em 5 linhas, gap 150, com o quadro largo de cada linha ao lado de quadros estreitos:

```json
"layout": { "gap": 150, "rows": [
  ["resumo", "evento", "fila", "mensagem"],
  ["timeline", "caminho", "pessoas"],
  ["acoes", "decisoes", "arquitetura"],
  ["numeros", "estado", "riscos"],
  ["frases", "auditoria", "cega"]
] }
```

## Mensagem pronta

Quando alguém deve respostas, o canvas entrega o texto:

- na língua de quem recebe, na voz do Daniel (`/home/danielhe4rt/anyhow/WRITING.md`);
- cada pergunta com a escolha dele, pra uma palavra bastar;
- um prazo pro silêncio ("se não ouvir até o stand-up de amanhã, vou com a minha escolha");
- a ação "mandar a mensagem" no `actions`, com dono e data.
