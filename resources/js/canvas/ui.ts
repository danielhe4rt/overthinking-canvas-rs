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
    const helpTx = hasTranscript ? ' · a timestamp opens the transcript' : '';
    return `<div class="ui bar-top">
  <div class="pill brand-pill"><span class="brand"><i${brandStyle}></i><span class="bt">${esc(brand)}</span> <small>${esc(brandSmall)}</small></span></div>
  <div class="pill" id="filters" aria-label="Filter by owner" hidden></div>
  <span class="sp"></span>
  <div class="pill" id="langs" role="group" aria-label="Language" hidden></div>
  <div class="pill" id="interact" role="group" aria-label="What a click on an item does" hidden>
    <button class="btn" data-interact="explore" aria-pressed="false" title="Click an item with a blue dot to read its details">Explore</button>
    <button class="btn" data-interact="ask" aria-pressed="false" title="Click an item to ask about it">Ask</button>
  </div>
  <div class="pill">
    <button class="btn" id="b-mode" title="Switch between canvas and reading"><span class="l" id="b-mode-l">Reading mode</span><span class="s" id="b-mode-s">List</span></button>
    <button class="btn" id="b-nav" title="Show or hide the index">Index</button>
    <button class="btn" id="b-fit"><span class="l">Overview</span><span class="s">All</span> <kbd>F</kbd></button>
    <button class="btn" id="b-tour"><span class="l">Present</span><span class="s">Tour</span> <kbd>T</kbd></button>
    <button class="btn" id="b-theme" hidden><span class="l" id="b-theme-l"></span><span class="s" id="b-theme-s"></span></button>
    <button class="btn" id="b-copy" hidden><span class="l">Copy actions (.md)</span><span class="s">Copy</span></button>
    <button class="btn" id="b-reset" title="Move the frames back to their original position">Reset layout</button>
  </div>
</div>
<div class="ui pill nav" id="nav"><div class="nt">Frames</div></div>
<div class="ui pill mm"><canvas id="minimap" width="220" height="150"></canvas>
  <div class="zoom"><button class="btn" id="z-out" aria-label="Zoom out">−</button><span id="z-val">100%</span><button class="btn" id="z-in" aria-label="Zoom in">+</button></div>
</div>
<div class="ui pill tour" id="tour"><button class="btn" id="t-prev" aria-label="Previous">←</button><div class="tt" id="t-title"></div><button class="btn" id="t-next" aria-label="Next">→</button><button class="btn" id="t-exit">Exit <kbd>Esc</kbd></button></div>
<div class="ui pill help" id="help"><kbd>drag</kbd> to pan · <kbd>Ctrl</kbd>+<kbd>wheel</kbd> to zoom · <kbd>double-click</kbd> to focus the frame${helpTx}</div>
<div class="ui pill drawer" id="drawer" hidden>
  <div class="dr-head"><b id="drTitle">Transcript</b><span class="sp"></span><button class="btn" id="dr-prev" aria-label="Previous block">←</button><button class="btn" id="dr-next" aria-label="Next block">→</button><button class="btn" id="dr-close">Close <kbd>Esc</kbd></button></div>
  <div class="dr-body" id="drBody"></div>
  <p class="dr-note">${esc(transcriptNote)}</p>
</div>
<div class="ui toast" id="toast"></div>
<div class="ui lightbox" id="lightbox" role="dialog" aria-modal="true" aria-label="Full-screen image" hidden>
  <div class="lb-stage" id="lb-stage"><img id="lb-img" alt=""></div>
  <button class="lb-nav lb-prev" id="lb-prev" aria-label="Previous image">←</button>
  <button class="lb-nav lb-next" id="lb-next" aria-label="Next image">→</button>
  <div class="lb-bar pill"><span class="lb-count" id="lb-count"></span><p class="lb-cap" id="lb-cap"></p><span class="lb-to" id="lb-to"></span><button class="btn" id="lb-close">Close <kbd>Esc</kbd></button></div>
</div>
<div class="ui dropzone" id="dropzone" hidden><span>Drop to add to the image board</span></div>`;
}
