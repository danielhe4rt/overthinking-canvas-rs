import { esc } from './blocks';

export interface UiOptions {
    brand: string;
    brandSmall: string;
    brandColors: string[];
    hasTranscript: boolean;
    transcriptNote: string;
}

export function uiHtml({ brand, brandSmall, brandColors, hasTranscript, transcriptNote }: UiOptions): string {
    const brandStyle =
        brandColors.length === 2 ? ` style="--b1:${esc(brandColors[0])};--b2:${esc(brandColors[1])}"` : '';
    const helpTx = hasTranscript ? ' · horário abre o transcript' : '';
    return `<div class="ui bar-top">
  <div class="pill"><span class="brand"><i${brandStyle}></i><span class="bt">${esc(brand)}</span> <small>${esc(brandSmall)}</small></span></div>
  <div class="pill" id="filters" aria-label="Filtrar por dono" hidden></div>
  <span class="sp"></span>
  <div class="pill">
    <button class="btn" id="b-mode" title="Alternar entre canvas e leitura"><span class="l" id="b-mode-l">Modo leitura</span><span class="s" id="b-mode-s">Lista</span></button>
    <button class="btn" id="b-nav" title="Mostrar ou esconder o índice">Índice</button>
    <button class="btn" id="b-fit"><span class="l">Visão geral</span><span class="s">Tudo</span> <kbd>F</kbd></button>
    <button class="btn" id="b-tour"><span class="l">Apresentar</span><span class="s">Tour</span> <kbd>T</kbd></button>
    <button class="btn" id="b-copy" hidden><span class="l">Copiar actionables (.md)</span><span class="s">Copiar</span></button>
    <button class="btn" id="b-reset" title="Volta os quadros pra posição original">Resetar layout</button>
  </div>
</div>
<div class="ui pill nav" id="nav"><div class="nt">Quadros</div></div>
<div class="ui pill mm"><canvas id="minimap" width="220" height="150"></canvas>
  <div class="zoom"><button class="btn" id="z-out" aria-label="Diminuir zoom">−</button><span id="z-val">100%</span><button class="btn" id="z-in" aria-label="Aumentar zoom">+</button></div>
</div>
<div class="ui pill tour" id="tour"><button class="btn" id="t-prev" aria-label="Anterior">←</button><div class="tt" id="t-title"></div><button class="btn" id="t-next" aria-label="Próximo">→</button><button class="btn" id="t-exit">Sair <kbd>Esc</kbd></button></div>
<div class="ui pill help" id="help"><kbd>arrastar</kbd> navega · <kbd>Ctrl</kbd>+<kbd>roda</kbd> zoom · <kbd>2×clique</kbd> foca o quadro${helpTx}</div>
<div class="ui pill drawer" id="drawer" hidden>
  <div class="dr-head"><b id="drTitle">Transcript</b><span class="sp"></span><button class="btn" id="dr-prev" aria-label="Bloco anterior">←</button><button class="btn" id="dr-next" aria-label="Próximo bloco">→</button><button class="btn" id="dr-close">Fechar <kbd>Esc</kbd></button></div>
  <div class="dr-body" id="drBody"></div>
  <p class="dr-note">${esc(transcriptNote)}</p>
</div>
<div class="ui toast" id="toast"></div>
<div class="ui lightbox" id="lightbox" role="dialog" aria-modal="true" aria-label="Imagem em tela cheia" hidden>
  <div class="lb-stage" id="lb-stage"><img id="lb-img" alt=""></div>
  <button class="lb-nav lb-prev" id="lb-prev" aria-label="Imagem anterior">←</button>
  <button class="lb-nav lb-next" id="lb-next" aria-label="Próxima imagem">→</button>
  <div class="lb-bar pill"><span class="lb-count" id="lb-count"></span><p class="lb-cap" id="lb-cap"></p><span class="lb-to" id="lb-to"></span><button class="btn" id="lb-close">Fechar <kbd>Esc</kbd></button></div>
</div>
<div class="ui dropzone" id="dropzone" hidden><span>Solte pra adicionar ao mural</span></div>`;
}
