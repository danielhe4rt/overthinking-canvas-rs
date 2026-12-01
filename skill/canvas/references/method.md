# Research: against shallow content

Shallow content is a summary of a summary. A good canvas is a reporter's research: each claim has a source, the outside state was checked, and what could not be checked shows up marked.

---

## 1. Start from the most raw

Use the first source in the row that exists. The others serve only to cross-check.

| Subject | Most raw | Material to check, not a source |
| --- | --- | --- |
| meeting | transcript (Meet, Zoom, Teams) | automatic notes (Gemini, Otter, Fireflies), someone's summary |
| work in progress | issue, PR, diff, CI, `git log` | PR description, status report, another agent's summary |
| code | the file and the line | README and docs (they can be old) |
| study or research | the primary source (paper, official doc, library code) | post, video, summary |

Read the main material in full. A sample misses the sentence that changes the reading.

## 2. Cross-check with the real state

Each claim about work ("it is done", "it already exists", "it is in review") becomes a check:

- **tracker:** state, owner, cycle, sub-issues, date of the last change;
- **repository:** does the branch exist? is the PR a draft? did CI run? how many commits behind the base? does it conflict? (`gh pr view <n> --json state,isDraft,mergeable,statusCheckRollup`, `gh pr checks <n>`, `git rev-list --count <branch>..<base>`);
- **code:** "X already exists" becomes `file:line`; "does not exist" becomes the grep that came back empty.

State changes. Write the time of the reading in the frame `badge` ("lido às 14:18"). Cross-check only by reading (Rules in `SKILL.md`).

## 3. Each claim with refs

- the `HH:MM:SS` time of the transcript block where the line is (opens the drawer at the correct point);
- issue id and `#PR` (with `refs.patterns`, they become links);
- `file:line` (becomes a tag);
- URL.

A claim without a ref becomes "não verificado" (not verified) in the text, or leaves the canvas.

## 4. Separate fact, hypothesis, and your own reading

- **checked fact:** `cards` with tone `solid`, `list` with style `checks`;
- **hypothesis:** `cards` with tone `dashed`, and "não testado" or "não verificado" in the text;
- **your own reading** (risks, recommendation): say it is yours (`badge: "leitura minha"`, `pick` in the `stickies`);
- **contradiction:** show the two lines, with the two times.

Concrete beats vague: a count ("13 decisões esperam alguém"), an absolute date (`03/12`, never "amanhã"), a name, a PR number.

## 5. Blind extraction

With a transcript or a long document, send a **new** agent (Agent tool, `general-purpose`) to read only the raw material. It does not see your draft or your conclusions. For this reason a fork does not work, because it inherits your context. The prompt:

```text
Read only this file: <path>. You have no other context.
Extract, each item with the HH:MM:SS time of the passage and the short literal line:
1. decisions (who accepted and with which words)
2. proposals without acceptance
3. postponed topics
4. actions: what, owner, stated deadline
5. questions left without an answer, and who owes the answer
6. contradictions: the same person, or the group, saying different things
7. lines that define the subject (5 to 10, literal)
8. words the transcription probably got wrong (wrong -> probable correct)
Quote, do not summarize. Do not invent an owner or a deadline.
```

Compare with your draft, item by item:

| Difference | What to do | `label` in `risks` |
| --- | --- | --- |
| it found it, you did not | add it | `novo` |
| you disagree | go back to the passage and fix whoever was wrong | `corrigi` |
| it matches | nothing | `confere` |
| nobody resolves it | leave it open, with the passage | `aberto` |

When the differences change the reading, they become a frame ("Extração cega"), with the count of what the agent found.

## 6. Audit the automatic notes

An automatic summary (Gemini, Meet, Otter, another agent) is material to check. Build a `table` with "disse", "o transcript mostra", a verdict (`confere`, `errado`, `incompleto`, `fora de contexto`, `omitido`), and refs. The last row says what the notes left out.

## 7. Transcription errors

Proper names, acronyms, and technical terms come out wrong in the transcript. Use the correct one in the canvas and list the corrections in a `chips` (`from` struck, `text` correct). What you did not resolve goes in a `text` with tone `subtle`.

## 8. The "so what"

- the `hero` states the thesis, not the agenda;
- each pending decision carries your recommendation (`pick`), so a one-word answer is enough;
- when the next step is to send something, the text goes ready in a `message`, in the language of the recipient and in Daniel's voice (`/home/danielhe4rt/anyhow/WRITING.md`).

---

## Checklist (step 2 of `SKILL.md`)

- [ ] the main material was read in full, and the list of sources has the path or URL of each one
- [ ] each factual claim has `refs`, or is marked as not verified
- [ ] the outside state (tracker, repository, code) was checked, with the time of the reading
- [ ] fact, hypothesis, and your own reading are separate
- [ ] the blind extraction ran and each difference was resolved (with a transcript or a long document)
- [ ] the automatic notes were audited (when they exist)
- [ ] the `hero` has a thesis, and each pending decision has a recommendation
