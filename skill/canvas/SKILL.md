---
name: canvas
description: 'Canvas infinito no daemon overthinking-canvas (MCP local): apura o material, publica, checa o visual e responde as perguntas presas nos itens. Use quando o Daniel pedir "canvas infinito", "organiza isso num canvas", "monta um canvas de …", "transforma essa reunião/transcript em canvas", "responde minhas perguntas do canvas" ou "o que eu perguntei no canvas".'
---

# canvas

Você faz a **apuração** e escreve o `canvas.json`. O daemon `overthinking-canvas` (`http://127.0.0.1:8090`) valida, versiona, renderiza, checa o visual e guarda as perguntas que o Daniel prende nos itens. Tudo passa pelas ferramentas MCP dele (tabela em "Ferramentas").

`<slug>` é sempre `<meta.date>-<meta.slug>`, a chave do canvas no daemon. O rascunho mora em `/tmp/canvas/<slug>/`.

## Criar um canvas

1. **Material bruto.** Junte o material mais bruto que existe: o transcript, não as notas automáticas; a issue e o PR, não o resumo de alguém; o código, não a descrição dele. Se o Daniel não passou o material, peça agora, dizendo qual ("o .txt do transcript do Meet"). Leia o principal inteiro.
   **Pronto quando:** você tem a lista das fontes, com caminho ou URL de cada uma, e leu o material principal do começo ao fim.

2. **Apuração.** Siga `references/method.md` inteiro. Se o material é reunião, stand-up ou call, leia também `references/meeting.md`.
   **Pronto quando:** o checklist do fim do `method.md` está todo marcado.

3. **Quadros.** Chame `canvas_catalog` e escolha os blocos pelo `x-use`; depois `canvas_catalog { blocks: [...] }` com os escolhidos, pra ler os campos e os `examples`. Um quadro, uma pergunta ou **tese**, e o título diz a tese ("O deploy de sexta depende de uma resposta", não "Status"). Número cuja forma conta a história (tendência, pico, proporção) vai em `chart`; 2 a 8 números soltos, em `bars` ou `stats`. Screenshot e evidência visual vão em `imageboard`. Usou `chart` ou `imageboard`? Leia `references/charts-and-images.md`. Planeje larguras e `layout.rows` com `references/layout.md`. Nenhum bloco serve e o `html` se repetiria? Leia `references/adding-blocks.md`.
   **Pronto quando:** cada quadro tem `id`, título-tese e blocos; cada bloco usado teve o `$defs` lido; `layout.rows` cobre todos os ids.

4. **Rascunho.** Chame `canvas_list { query: "<meta.slug>" }`: se o `<slug>` já existe e é outro assunto, troque o `meta.slug` (o mesmo `<slug>` vira versão nova daquele canvas). Escreva `/tmp/canvas/<slug>/canvas.json` (forma em "Documento"). Com transcript, copie o arquivo bruto pra `sources/transcript.txt` e cubra toda conversa pessoal com `redact` (`references/meeting.md`).
   **Pronto quando:** o arquivo existe, a pasta se chama `<meta.date>-<meta.slug>`, e nenhum trecho pessoal ficou fora de um `redact`.

5. **Validar.** `canvas_validate { path }`. Corrija cada erro pelo caminho do campo e chame de novo. Resolva os avisos também: owner fora de `people`, travessão, `redact` que não achou o trecho, `html` usado.
   **Pronto quando:** `ok: true`, `errors` vazio, e cada aviso que sobrou tem um motivo que você sabe dizer.

6. **Publicar.** `canvas_publish { path, note }`, com `note` dizendo o que é a versão ("primeira versão", "corrige overflow em riscos").
   **Pronto quando:** a resposta traz `slug`, `version` e `url`.

7. **Checar.** `canvas_check { slug, frames: true }`. Abra com Read **cada** screenshot: `overview`, `mobile` e todos os de `frames`. Corrija o rascunho pela tabela de `references/layout.md` e pelo que você viu, e volte ao passo 5. Cada volta publica uma versão nova; é assim mesmo.
   **Pronto quando:** `ok: true`, `problems` vazio, e você leu todos os screenshots da última versão sem achar texto cortado, quadro vazio, bloco quebrado ou SVG ilegível. Se o documento está certo e o defeito continua, ele é do motor: pare e relate ao Daniel com o `report`.

8. **Entregar.** Responda com a URL `http://127.0.0.1:8090/c/<slug>`, a versão, a tese em duas a quatro linhas e a lista do que ficou não verificado. Ofereça em uma linha publicar no claude.ai. Se o Daniel aceitar: `canvas_export { slug }` e a Artifact tool com `file_path` igual ao `path` devolvido (fica privado).
   **Pronto quando:** a mensagem tem a URL, a versão e a lista do não verificado.

## Responder perguntas

1. `canvas_questions { status: "open" }`, com `slug` se o Daniel falou de um canvas só. Lista vazia: diga isso e pare.
   **Pronto quando:** você tem a lista e sabe de que canvas é cada pergunta.

2. Pra cada pergunta, leia `body`, `label`, `frame_title`, o `item` (o snapshot do que ele clicou, na `version_number` em que perguntou) e a thread em `replies`: se ele respondeu depois, a pergunta é a última fala dele. Vá na fonte do item: os `refs` dele (trecho do transcript, issue, PR, arquivo) e o que mais a apuração pedir (`references/method.md`). Precisa do quadro em volta? `canvas_get { slug, version: version_number }`.
   **Pronto quando:** cada pergunta tem uma resposta com refs concretos, ou um "não achei" que diz onde você procurou.

3. Se a resposta muda o canvas, edite (seção abaixo) e guarde a versão nova. Depois, pra cada pergunta: `canvas_answer { question_id, body, version }`, com `version` só quando a resposta virou versão. O `body` começa pela resposta, traz os refs (`00:14:25`, `ACME-12`, `#34`) e diz o que mudou ("corrigi na v3: ...").
   **Pronto quando:** toda pergunta da lista do passo 1 recebeu `canvas_answer`, e o Daniel recebeu um resumo com o `label`, a resposta curta e a versão nova de cada uma.

## Pôr imagens

1. **Conferir.** Abra cada imagem com Read e passe pela regra do WaifuVault (Regras) e pelo checklist de `references/charts-and-images.md`.
   **Pronto quando:** cada imagem foi vista e nenhuma mostra segredo, dado pessoal ou conteúdo de cliente que o Daniel não pediu.

2. **Subir.** `canvas_upload_image { path }` pra cada uma.
   **Pronto quando:** cada imagem tem `url`, `width` e `height` na mão.

3. **Pôr no canvas.** Cada imagem vira um item de `imageboard`: `{ src: url, width, height, caption, points_to }`. A `caption` diz o que a imagem prova; `points_to` leva a um `frame`, um `anchor` ou uma `url`. Num canvas publicado, parta do `canvas_get` (seção "Editar"). Depois, os passos 5 a 7 de "Criar".
   **Pronto quando:** a versão nova está publicada e o screenshot do quadro mostra as imagens com legenda.

## Editar um canvas publicado

`canvas_get { slug, write_to: "/tmp/canvas/<slug>/canvas.json" }`, edite, e siga os passos 5 a 7 de "Criar". O `canvas_get` escreve só o documento: se ele tem `sources.transcript`, ponha o transcript bruto de novo em `sources/` (o mesmo arquivo, com o mesmo `redact`) antes de validar. Se o arquivo bruto não existe mais, avise o Daniel antes de publicar.

A pergunta se prende pela posição (`/frames/3/body/1/items/2`) e pelo `id` do quadro. Pra ela continuar no item certo:

- mantenha o `id` e a posição de cada quadro em `frames`; quadro novo entra no fim de `frames`, e o lugar dele no canvas vem de `layout.rows`;
- bloco e item novos entram no fim do array;
- corrija um item no lugar (ou marque `~~riscado~~`) em vez de apagar ou reordenar: apagar desloca os vizinhos, e uma pergunta antiga pode aparecer presa no item errado.

## Documento

O schema do servidor manda; o `canvas_validate` aponta o caminho de cada erro. O `canvas_catalog` cobre os blocos, e a raiz é esta:

| Chave | Forma |
| --- | --- |
| `meta` | `slug` (kebab, sem data), `title` e `date` (`AAAA-MM-DD`, a data do material) obrigatórios. `summary` é a tese numa frase e vai pro card da lista. `kind` (`meeting`, `kickoff`, `study`, `report`, `plan`, `retro`), `project` e `tags` alimentam os filtros. |
| `people` | `{ "<id>": { name, color, full?, initials?, role?, aliases? } }`. `aliases` são os nomes exatos do transcript. O id `none` é reservado pra "Sem dono". |
| `refs.patterns` | `[{ match, url, kind }]`: `match` é regex do token inteiro, `url` usa `$0` e `$1`, `kind` é `issue`, `pr` ou `link`. |
| `sources.transcript` | `{ file, format: "meet" \| "json", redact: [{ from, to, note }], note }`. `file` é relativo à pasta do `canvas.json`. |
| `frames` | `[{ id, title, body: [blocos], band?, width?, badge?, nav?, owner? }]`. A ordem é a ordem de leitura. |
| `links` | `[{ from, to, label }]`, entre ids de quadro. |
| `layout` | `{ rows: [[ids]], gap }`. |
| `tour` | ids, ou `{ frame, from, to, label }` pra uma fatia de quadro largo. |

Formatos que os blocos usam:

- **md**: `**negrito**`, `` `código` ``, `==destaque==`, `~~riscado~~`, `[rótulo](url)`.
- **refs**: tokens separados por espaço (`"00:06:50 ACME-12 #34 src/app.rs:108"`) ou lista de strings e `{ label, url }`. `HH:MM:SS` abre o transcript no trecho, token que casa com `refs.patterns` vira link, o resto vira etiqueta.
- **color**: `ink`, `red`, `mint`, `navy`, `blue`, `yellow`, `purple`, `orange`, `teal`, `gray`, `pink`, `brown`, um id de pessoa ou `#hex`.
- **owner**: id de `people` ou `none`. Liga o item ao filtro por dono.

## Ferramentas

| Ferramenta | Entrada | Saída |
| --- | --- | --- |
| `canvas_catalog` | `{ blocks? }` | catálogo compacto; com `blocks`, o `$defs` completo de cada um, com `examples` |
| `canvas_validate` | `{ path?, document?, base_dir? }` | `{ ok, errors[], warnings[] }`, sem gravar |
| `canvas_publish` | `{ path?, document?, base_dir?, note? }` | `{ slug, version, url, warnings[] }`, ou `isError` com `errors[]` |
| `canvas_list` | `{ query?, kind?, project? }` | resumos dos canvases |
| `canvas_get` | `{ slug, version?, write_to? }` | o documento (ou o caminho escrito) e as versões |
| `canvas_questions` | `{ slug?, status? }`, status `open`, `answered`, `resolved` ou `all` | perguntas com `anchor`, `frame_id`, `frame_title`, `label`, `item`, `version_number`, `replies` e `url` |
| `canvas_answer` | `{ question_id, body, version? }` | grava a resposta (autor `agent`) e marca `answered` |
| `canvas_check` | `{ slug, version?, frames? }` | `{ ok, problems[], warnings[], report, screenshots: { overview, thumb, mobile, frames } }` |
| `canvas_export` | `{ slug, version?, write_to? }` | `{ path }` do HTML autocontido |
| `canvas_upload_image` | `{ path }`, PNG, JPEG, GIF ou WebP até 20 MB | `{ url, width, height, sha256, reused }`. Sobe pro WaifuVault e não mexe em canvas nenhum |

Mande `path`, não `document`: o transcript resolve a partir da pasta do `canvas.json`. A resposta de cada ferramenta é JSON em texto. No Claude Code os nomes chegam como `mcp__<servidor>__canvas_*`; se aparecerem só como nome (deferred), carregue com `ToolSearch` antes de chamar.

## Se o MCP não responder

1. `claude mcp list`: o servidor do canvas está registrado e conectado? Se não está, o Daniel registra com o `claude mcp add` que o `scripts/install.sh` do servidor imprime; vale a partir da próxima sessão.
2. `curl -fsS http://127.0.0.1:8090/up`: o daemon responde?
3. `systemctl --user status overthinking-canvas`: se está `inactive`, rode `systemctl --user start overthinking-canvas` uma vez e repita o passo 2. Se está `failed` ou não sobe, mostre ao Daniel as últimas linhas de `journalctl --user -u overthinking-canvas -n 30` e pare.

Daemon de pé mas sem as ferramentas nesta sessão: chame o mesmo endpoint por HTTP.

```bash
curl -fsS http://127.0.0.1:8090/api/mcp \
  -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"canvas_validate","arguments":{"path":"/tmp/canvas/2026-12-01-retro/canvas.json"}}}' \
  | jq -r '.result.content[0].text'
```

O HTML do canvas sai só do daemon. Enquanto ele estiver fora, deixe o rascunho pronto em `/tmp/canvas/<slug>/` e diga ao Daniel o que falta.

## Regras

- A entrega é o link. A verificação visual é o `canvas_check`; o navegador fica com o Daniel.
- O canvas mora no daemon e não passa pelo `artifact-path` (decisão do Daniel em 01/12/2026).
- Texto em pt-BR, direto, sem travessão "—" e sem emoji (`/home/danielhe4rt/anyhow/WRITING.md`). Citação literal fica na língua original.
- Conteúdo de cliente fica na máquina: o claude.ai só recebe o export quando o Daniel aceita.
- **URL do WaifuVault é pública pra quem tiver o link.** Suba só imagem sem credencial, token, segredo ou dado pessoal; screenshot com conteúdo de cliente, só quando o Daniel pediu aquela imagem.
- Tracker e repositório são só leitura: comentar, mover ou editar issue e PR só com pedido explícito.
