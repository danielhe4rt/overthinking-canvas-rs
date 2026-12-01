# Gráficos (`chart`) e imagens (`imageboard`)

---

## 1. `chart` ou um bloco mais leve

O gráfico ganha o lugar quando a **forma** é o ponto: a tendência, o pico, a proporção. Se uma frase diz o número, não desenhe.

| O que você quer mostrar | Bloco |
| --- | --- |
| 2 a 8 números soltos, um por item (linhas por PR, custo por opção) | `bars` |
| faixa de números curtos que contam uma história (0 CI, 46 commits atrás) | `stats` |
| número grande sem eixo (dias até o prazo) | `counters` |
| série no tempo, antes e depois de um evento | `chart` `line` ou `area` |
| muitos itens ou várias séries por categoria | `chart` `bar` (`stacked`, `horizontal`) |
| parte do todo | `chart` `donut` |
| meta atingida em % | `chart` `radialBar` |
| perfil em várias dimensões | `chart` `radar` |
| densidade (dia × hora, serviço × semana) | `chart` `heatmap` |
| correlação entre duas medidas | `chart` `scatter` |

Mais de 4 séries no mesmo gráfico vira ruído: divida em dois gráficos lado a lado (`columns`) ou mostre só as que contam a história.

## 2. Escrever as séries

- `categories` é o eixo x, na ordem. Cada `series[].data` tem o mesmo tamanho e a mesma ordem de `categories`.
- Buraco no dado é `null`, não `0`. O zero mente.
- `name` da série é curto: aparece na legenda e no tooltip. A unidade vai no `y_format`, não no nome.
- `y_format` usa `{v}`: `"{v} ms"`, `"R$ {v}"`, `"{v}%"`.
- `color` pela paleta: `red` no que dói, `mint` no que está bom, `gray` ou `ink` na referência. Sem cor, o motor escolhe.
- `stacked` só quando a soma faz sentido (chamados por tipo, por semana). `horizontal` quando os rótulos são longos.
- Barra com linha no mesmo gráfico: `type` por série (`bar` pro volume, `line` pra taxa). As duas dividem o eixo y; se as escalas brigam, faça dois gráficos.
- Datas irregulares: `x_type: "datetime"` e `data` em pares `{ x: "2026-11-24", y: 820 }`. Dias seguidos cabem em `categories` (`"24/11"`).
- `scatter`: pares `{ x, y }` numéricos e `x_type: "numeric"`.
- `heatmap`: cada série é uma linha (`name` é o rótulo da linha) e `categories` são as colunas.
- `y_min: 0` em barra. Linha pode cortar o eixo, mas diga no `note`.

### Pizza, donut e radialBar

- `categories` são os rótulos das fatias e a **primeira** série tem os valores.
- Até 6 fatias. O resto vira uma fatia "outros".
- Prefira `donut` a `pie`: o miolo deixa o rótulo respirar.
- `radialBar` espera valores de 0 a 100 (percentual). Converta antes.

### Anotações

- `{ y, label }` é uma linha horizontal: meta, SLA, limite. `{ x, label }` é uma linha vertical: deploy, incidente, mudança de time. O `x` é um valor de `categories`.
- Rótulo de até ~12 caracteres ("meta", "deploy do cache"). `color: "mint"` pra meta, `red` pra limite ou incidente.
- Até 3 por gráfico. Conte o evento também no `note`, com `refs`.

### Título, nota e fonte

- `title` é a tese do gráfico ("p95 voltou pra baixo da meta depois do cache"), não o nome da métrica ("Latência").
- `note` lê o gráfico numa frase. `refs` diz de onde veio cada número: dashboard, query, arquivo, trecho do transcript. Número sem fonte segue a regra do `method.md`: marque como não verificado ou tire.
- `height` e `apex`: veja `layout.md`. `apex` é escape pro que o schema não cobre; diga na entrega o que você mudou com ele.

## 3. Imagens

### Antes de subir

A URL do WaifuVault é **pública** pra quem tiver o link. Abra cada imagem com Read antes de subir e confira:

- nada de senha, token, chave, `.env`, cookie, cabeçalho de autenticação, QR code de login;
- nada de dado pessoal de terceiro (e-mail, telefone, documento);
- conteúdo de cliente só quando o Daniel pediu aquela imagem no canvas.

Achou algo? Recorte ou cubra antes (ex.: ImageMagick `-region` com `-fill black -colorize 100`) e abra de novo pra conferir. Na dúvida, pergunte ao Daniel e não suba.

Formatos: PNG, JPEG, GIF e WebP, até 20 MB. Screenshot em PNG.

### Subir

`canvas_upload_image { path }` devolve `{ url, width, height, sha256, reused }`. `reused: true` quer dizer que o mesmo arquivo já estava lá: nada subiu de novo. A ferramenta não mexe em canvas nenhum.

### O item

```json
{
  "src": "https://waifuvault.moe/f/…/login.png",
  "width": 1440,
  "height": 900,
  "caption": "Login aceita **senha vazia** em produção (28/11)",
  "points_to": { "anchor": "/frames/4/body/1/items/2" },
  "refs": "ACME-88"
}
```

- `width` e `height`: copie da resposta do upload. Sem eles o layout pula e o validate avisa.
- `caption` diz o que a imagem **prova**, não o que ela é: "Login aceita senha vazia", não "Tela de login". Até duas linhas; o detalhe fica no texto do quadro.
- `alt`: escreva quando a legenda é a conclusão e não descreve o que se vê ("formulário de login com o campo senha vazio e a mensagem Bem-vindo").

### `points_to`: um entre três, ou nenhum

| Use | Quando |
| --- | --- |
| `frame` | a imagem sustenta a tese do quadro inteiro |
| `anchor` | a imagem prova um item só (um risco, uma ação). O valor é o JSON Pointer do item (`/frames/<i>/body/<j>/items/<k>`), contado no documento do `canvas_get`. As regras de "Editar" do `SKILL.md` valem aqui: mexer na ordem desloca a âncora |
| `url` | a origem ou a correção mora fora: PR, issue, Figma, dashboard. `label` curto: `"#42"`, `"ACME-88"`, `"Figma"` |
| nada | a imagem fala sozinha |

O chip mostra o título do quadro, o rótulo do item ou o domínio da URL. Ponha `label` quando esse padrão não diz nada.

### O mural

- `layout: "mural"` (polaroids) pra evidência solta. `layout: "grid"` pra sequência (passo a passo) e antes × depois.
- `cols: 2` pra screenshots largos de desktop, 3 ou 4 pra telas de celular.
- Uma a três imagens de um assunto: o `imageboard` entra no quadro que elas sustentam. Mais que isso: um quadro próprio ("Evidências", com título-tese), vizinho do quadro que prova.

### Imagens que o Daniel colou

O Daniel cola ou arrasta screenshots no viewer. Cada uma vira uma versão nova com autor `me`: no mural sob o ponteiro, ou no primeiro `imageboard`, ou num quadro novo `imagens` no fim. Ao editar:

- parta sempre da última versão (`canvas_get`) e mantenha essas imagens;
- se nasceu o quadro `imagens`, você pode dar um título-tese e mudar o lugar dele em `layout.rows`, mas o `id` e a posição em `frames` ficam;
- pra ver uma imagem, baixe o `src` com `curl -fsS -o /tmp/canvas/<slug>/sources/<nome>` e abra com Read. Ela é material: entra na apuração como qualquer outra fonte.
