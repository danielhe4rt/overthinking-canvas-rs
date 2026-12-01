# Apuração: contra o conteúdo raso

Conteúdo raso é resumir o resumo. Um canvas bom é apuração de repórter: cada afirmação tem fonte, o estado de fora foi conferido, e o que não deu pra conferir aparece marcado.

---

## 1. Comece pelo mais bruto

Use a primeira fonte da linha que existir. As outras servem só pra cruzar.

| Assunto | Mais bruto | Material a conferir, não fonte |
| --- | --- | --- |
| reunião | transcript (Meet, Zoom, Teams) | notas automáticas (Gemini, Otter, Fireflies), resumo de alguém |
| trabalho em andamento | issue, PR, diff, CI, `git log` | descrição do PR, status report, resumo de outro agente |
| código | o arquivo e a linha | README e docs (podem estar velhos) |
| estudo ou pesquisa | a fonte primária (paper, doc oficial, código da lib) | post, vídeo, resumo |

Leia o material principal inteiro. Amostra perde a frase que muda a leitura.

## 2. Cruze com o estado real

Toda afirmação sobre trabalho ("está pronto", "já existe", "está em review") vira uma conferência:

- **tracker:** estado, dono, ciclo, sub-issues, data da última mudança;
- **repositório:** a branch existe? o PR é draft? o CI rodou? quantos commits atrás da base? conflita? (`gh pr view <n> --json state,isDraft,mergeable,statusCheckRollup`, `gh pr checks <n>`, `git rev-list --count <branch>..<base>`);
- **código:** "já existe X" vira `arquivo:linha`; "não existe" vira o grep que voltou vazio.

Estado muda. Anote a hora da leitura no `badge` do quadro ("lido às 14:18"). Cruze só lendo (Regras do `SKILL.md`).

## 3. Toda afirmação com refs

- horário `HH:MM:SS` do bloco do transcript onde está a fala (abre a gaveta no ponto certo);
- id de issue e `#PR` (com `refs.patterns`, viram link);
- `arquivo:linha` (vira etiqueta);
- URL.

Afirmação sem ref vira "não verificado" no texto, ou sai do canvas.

## 4. Separe fato, hipótese e leitura sua

- **fato conferido:** `cards` com tone `solid`, `list` com style `checks`;
- **hipótese:** `cards` com tone `dashed`, e "não testado" ou "não verificado" no texto;
- **leitura sua** (riscos, recomendação): diga que é sua (`badge: "leitura minha"`, `pick` nos `stickies`);
- **contradição:** mostre as duas falas, com os dois horários.

Concreto vence vago: contagem ("13 decisões esperam alguém"), data absoluta (`03/12`, nunca "amanhã"), nome, número do PR.

## 5. Extração cega

Com transcript ou documento longo, mande um agente **novo** (Agent tool, `general-purpose`) ler só o material bruto. Ele não vê o seu rascunho nem as suas conclusões; por isso não serve fork, que herda o seu contexto. O prompt:

```text
Leia só este arquivo: <caminho>. Você não tem outro contexto.
Extraia, cada item com o horário HH:MM:SS do trecho e a fala literal curta:
1. decisões (quem aceitou e com que palavras)
2. propostas sem aceite
3. temas adiados
4. ações: o quê, dono, prazo dito
5. perguntas que ficaram sem resposta, e quem deve a resposta
6. contradições: a mesma pessoa, ou o grupo, dizendo coisas diferentes
7. falas que definem o assunto (5 a 10, literais)
8. palavras que a transcrição provavelmente errou (errada -> provável certa)
Cite, não resuma. Não invente dono nem prazo.
```

Compare com o seu rascunho, item a item:

| Diferença | O que fazer | `label` no `risks` |
| --- | --- | --- |
| ele achou, você não | incorpore | `novo` |
| vocês discordam | volte ao trecho e corrija quem errou | `corrigi` |
| bate | nada | `confere` |
| ninguém resolve | deixe aberto, com o trecho | `aberto` |

Quando as diferenças mudam a leitura, elas viram um quadro ("Extração cega"), com a contagem do que o agente achou.

## 6. Audite as notas automáticas

Resumo automático (Gemini, Meet, Otter, outro agente) é material a conferir. Monte um `table` com "disse", "o transcript mostra", veredito (`confere`, `errado`, `incompleto`, `fora de contexto`, `omitido`) e refs. A última linha diz o que ficou de fora das notas.

## 7. Erros de transcrição

Nome próprio, sigla e termo técnico saem errados no transcript. Use o certo no canvas e liste as correções num `chips` (`from` riscado, `text` certo). O que você não resolveu vai num `text` com tone `subtle`.

## 8. O "e daí"

- o `hero` diz a tese, não a pauta;
- toda decisão pendente leva a sua recomendação (`pick`), pra uma resposta de uma palavra bastar;
- quando o próximo passo é mandar algo, o texto vai pronto num `message`, na língua de quem recebe e na voz do Daniel (`/home/danielhe4rt/anyhow/WRITING.md`).

---

## Checklist (passo 2 do `SKILL.md`)

- [ ] o material principal foi lido inteiro, e a lista de fontes tem caminho ou URL de cada uma
- [ ] cada afirmação factual tem `refs`, ou está marcada como não verificada
- [ ] o estado de fora (tracker, repositório, código) foi conferido, com a hora da leitura
- [ ] fato, hipótese e leitura sua estão separados
- [ ] a extração cega rodou e cada diferença foi resolvida (com transcript ou documento longo)
- [ ] as notas automáticas foram auditadas (quando existem)
- [ ] o `hero` tem uma tese, e cada decisão pendente tem recomendação
