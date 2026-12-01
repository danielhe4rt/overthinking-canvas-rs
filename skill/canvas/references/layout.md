# Layout e leitura do `canvas_check`

---

## Como o canvas se arruma

- **`frames`** é a ordem de leitura: o número do quadro (01, 02), o modo lista, o mobile e o tour padrão.
- **`layout.rows`** só posiciona no canvas. Cada linha fica centralizada, com `gap` entre quadros (padrão 150, de 60 a 400). Sem `rows`, o motor empacota na ordem de `frames` mirando proporção ~1,6. Defina `rows` quando a leitura pede vizinhos (a pergunta ao lado da mensagem que responde, a timeline ao lado do caminho crítico).
- **`width`** por conteúdo:

| Conteúdo | `width` |
| --- | --- |
| texto corrido, `hero`, `people` | 720 a 1100 |
| duas colunas, tabela média | 1300 a 1600 |
| grade de 4 colunas, `actions` com vários donos, `stickies` | 1600 a 2400 |
| `timeline` | 2400 a 3600 (~170 px por dia) |
| um `chart` | 720 a 1100 |
| dois `chart` lado a lado (`columns`) | 1300 a 1800 |
| `imageboard` com 1 a 3 imagens | 1100 a 1600 |
| `imageboard` com 4 ou mais, mural de evidências | 1600 a 2400 |

### Altura de gráfico e de mural

- `chart.height` padrão é 300. Use 220 a 260 em `columns`, 360 a 420 com muitas categorias ou rótulos longos, e no `heatmap` ~30 px por linha mais 80. O gráfico não encolhe pra caber: a altura entra inteira na altura do quadro, então nivele com os vizinhos da linha.
- Na prática, `width` e `height` são obrigatórios em cada imagem do `imageboard`. Sem eles a altura do mural só existe depois que a imagem carrega, o layout pula e o validate avisa.
- O mural cresce em linhas de `cols` imagens. Com screenshots de desktop (16:10), `cols: 2` num quadro de 1300 dá ~380 px de altura por linha, mais a legenda; mais de duas linhas pede quadro mais largo ou mais `cols`.

## Armadilhas

### Visão geral minúscula

Quadros empilhados em coluna derrubam o zoom da visão geral pra ~9%. Monte linhas largas e de altura parecida, mirando proporção ~1,6 no conjunto; 15 quadros cabem bem em 5 linhas de 3 ou 4. Um quadro muito mais alto que os vizinhos da linha abre buraco e estica tudo: quebre o conteúdo em colunas (`columns`, `risks.cols: 2`, `cards.cols`, `stickies.cols`, `quotes.cols`), alargue o quadro ou divida em dois.

### Rótulo de link cortado

Os links ficam numa camada embaixo dos quadros. Entre vizinhos, o rótulo precisa caber no gap: ~11 px por caractere mais 24 px. Com gap 150, até ~11 caracteres ("destrava", "vira ação", "corrige"). Rótulo maior pede gap maior. Use até ~6 links, só pra relação que muda a leitura.

### Overflow

Elemento mais largo que o quadro: tabela com muita coluna, token longo sem quebra (URL, caminho), linha longa no `body` do `message`, SVG sem `viewBox`. Alargue o quadro, tire colunas, mova a URL pra `refs`, ponha `viewBox` no SVG.

### Timeline lotada

Os cards se distribuem sozinhos em 4 faixas. Muitos eventos no mesmo dia se atropelam: junte num evento só, alargue o quadro (~170 px por dia) e guarde `big` pros marcos.

### Imagem quebrada

Imagem que não carrega em 4 s vira placeholder e entra em `report.warnings`. Confira se o `src` abre (`curl -fsSI <src>`) e suba de novo com `canvas_upload_image` se o link morreu.

### SVG ilegível

Texto de SVG encolhe junto com o `viewBox`. Use um `viewBox` da ordem da largura do quadro e as classes do catálogo (`.t1`, `.t2`, `.t3`), que já têm tamanho legível.

---

## Lendo o `canvas_check`

A saída é `{ ok, problems[], warnings[], report, screenshots }`. `ok` só vale `true` com `problems` vazio. `warnings` são os avisos do validate (owner fora de `people`, travessão, `redact` sem trecho, `html` usado): resolva também.

| Campo do `report` | Problema quando | Correção |
| --- | --- | --- |
| `overview_zoom` | < 0,12 | menos linhas e mais largas ("Visão geral minúscula") |
| `aspect` | fora de 0,9 a 2,6 | abaixo de 0,9 o conjunto está alto: junte linhas; acima de 2,6 está largo: quebre a linha mais comprida |
| `overlaps` `[[a, b]]` | qualquer par | confira `width` e `rows`; com `rows` certas, o defeito é do motor: relate |
| `overflow` `[{ frame, anchor, scroll, client }]` | qualquer item | `anchor` aponta o bloco que vaza ("Overflow") |
| `cut_labels` `[{ label, from, to, frame }]` | qualquer item | encurte o `label`, aumente o `gap`, ou ligue quadros vizinhos; `frame` é o quadro que cobre o rótulo |
| erro de JS (em `problems`) | qualquer | defeito do motor: relate ao Daniel com a mensagem |

O `report` traz também `booted`, `viewport` e `frames` (a contagem). `booted: false` é defeito do motor.

### Screenshots

| Chave | O que é | O que procurar |
| --- | --- | --- |
| `overview` | 1600×1000, visão geral | equilíbrio, buraco entre quadros, um quadro engolindo os outros |
| `thumb` | 1200×750, sem UI; vira o card da lista | a forma do canvas e o `hero` reconhecíveis |
| `mobile` | 390×844, modo lista | a ordem de cima pra baixo faz sentido, nada cortado na lateral |
| `frames.<id>` | cada quadro focado | texto cortado, bloco vazio, refs no lugar, SVG legível |

Se o screenshot de um quadro mostra a visão geral em vez do quadro, o foco por `#<id>` falhou no motor. Relate; o documento está certo.
