# Criar um bloco novo

---

## Quando

- nenhum bloco do `canvas_catalog` serve, nem compondo primitivas (`columns` com `list`, `cards`, `table`);
- o `html` resolveria, mas o mesmo padrão já apareceu ou vai aparecer duas vezes;
- a forma precisa de comportamento (estado salvo, data recalculada, posição calculada).

O nome descreve a **forma**, não o conteúdo: `matrix`, `scorecard`, `kanban`, `gauge`. Um nome como `riscos-do-cliente` prende o bloco a um canvas só. O Daniel deu liberdade pra criar blocos: crie, e diga na entrega qual bloco nasceu e por quê.

## Onde

O motor e o schema moram no servidor. Por enquanto ele fica em `~/dev/canvas`, e o caminho pode mudar: confirme com `systemctl --user cat overthinking-canvas` (o `APP_BASE_PATH` da unit). Abaixo, `<base>` é esse caminho.

| Arquivo | O que entra |
| --- | --- |
| `<base>/resources/canvas/schema.json` | `$defs["block.<nome>"]` e o `$ref` em `$defs.block.oneOf` |
| `<base>/resources/js/canvas/blocks.ts` | o renderer, com `data-anchor` |
| `<base>/resources/js/canvas/canvas.css` | o estilo, mais `body.list` e o mobile |
| `<base>/resources/canvas/examples/minimal.json` | um uso do bloco |

Guarde uma cópia dos quatro arquivos no scratchpad antes de editar.

## 1. Schema

Em `$defs`:

```json
"block.matrix": {
  "x-kind": "component",
  "x-use": "Matriz 2×2: esforço × impacto, urgência × importância. Cada item cai num quadrante.",
  "type": "object",
  "required": ["type", "items"],
  "additionalProperties": false,
  "properties": {
    "type": { "const": "matrix" },
    "x": { "type": "string" },
    "y": { "type": "string" },
    "items": {
      "type": "array",
      "minItems": 1,
      "items": {
        "type": "object",
        "required": ["title", "quadrant"],
        "additionalProperties": false,
        "properties": {
          "title": { "$ref": "#/$defs/md" },
          "text": { "$ref": "#/$defs/md" },
          "quadrant": { "enum": ["tl", "tr", "bl", "br"] },
          "refs": { "$ref": "#/$defs/refs" },
          "owner": { "$ref": "#/$defs/owner" }
        }
      }
    }
  },
  "examples": [
    { "type": "matrix", "x": "esforço", "y": "impacto", "items": [{ "title": "Cache do catálogo", "quadrant": "tr", "refs": "ACME-12" }] }
  ]
}
```

E em `$defs.block.oneOf`: `{ "$ref": "#/$defs/block.matrix" }`.

- `x-kind`: `primitive` quando só compõe forma; `component` quando tem comportamento ou forma própria.
- `x-use`: quando usar, numa frase, em pt-BR, sem travessão. É o que o `canvas_catalog` mostra.
- `examples`: pelo menos um, completo e válido.
- Itens num array `items`, com o texto principal em `title` ou `text`: o `label` de uma pergunta presa no item sai do primeiro campo não vazio entre `title`, `text`, `label`, `name`, `quote` e `what`.
- `md`, `refs`, `owner` e `color` entram por `$ref`.

## 2. Renderer

O `blocks.ts` tem um renderer de string por tipo. Copie a forma do vizinho mais parecido (`risks` pra itens com nível, `cards` pra grade, `list` pra lista):

- recebe o bloco e o contexto, devolve HTML em string;
- escapa todo texto, passa campo md pelo helper de md e refs pelo helper de refs;
- põe `data-anchor` na raiz do bloco e em cada item (`<âncora do bloco>/items/<n>`), montado do mesmo jeito que os vizinhos montam;
- liga o dono pelo mesmo helper dos vizinhos (alimenta o filtro);
- deixa comportamento no `runtime.ts`, como fazem `actions` e `timeline`; o HTML do bloco não leva `<script>`.
- conteúdo que termina depois (gráfico, imagem) termina **antes** do layout e do `data-booted`, como `chart` e `imageboard` fazem, e é destruído no `destroy()`. Senão o check mede o quadro antes da hora.
- biblioteca nova entra por import estático: o `standalone.ts` sai num chunk só, sem import dinâmico.

## 3. CSS

No `canvas.css`, com os tokens e a paleta que já existem:

- o bloco no canvas;
- a regra `body.list` (modo leitura: largura fluida, uma ou duas colunas);
- o mobile, dentro do `@media (max-width:760px)`.

## 4. Exemplo

Ponha o bloco no `minimal.json`, num quadro que já existe ou num novo. O minimal tem cada bloco pelo menos uma vez.

## 5. Rebuild e checagem

```bash
cd <base>
npm run build                  # motor e páginas
cargo build --release          # o schema entra no binário
cargo test                     # teste que conta os blocos pode pedir o novo
systemctl --user restart overthinking-canvas
curl -fsS http://127.0.0.1:8090/up
```

Depois, pelo MCP:

1. `canvas_catalog { blocks: ["<nome>"] }` mostra o bloco novo;
2. `canvas_publish { path: "<base>/resources/canvas/examples/minimal.json", note: "bloco <nome>" }`;
3. `canvas_check { slug: "<meta.date>-<meta.slug do minimal>", frames: true }`, e leia o screenshot do quadro que tem o bloco.

**Pronto quando:** o check do minimal sai com `ok: true`, o screenshot mostra o bloco como você desenhou, e o canvas que pediu o bloco passa no `canvas_validate`.
