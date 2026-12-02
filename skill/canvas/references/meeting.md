# Recipe: meeting, stand-up, call

A meeting becomes a canvas when the canvas answers three things: what changed, who owes what by when, and what was left without an answer. The agenda does not matter. The thesis does.

---

## Material

- **Raw transcript** in `sources/transcript.txt`. Format `meet` (default): a line with only `HH:MM:SS` opens the block, and the next lines are `Name: line`. Other format: convert it to `json` (`[{ "t": "HH:MM:SS", "lines": [["<id>", "line"]] }]`) in `sources/transcript.json`, with `format: "json"`, the `people` ids as speakers, and the personal passage already removed from the file.
- **`people[id].aliases`** with the names exactly as they appear in the transcript ("Ana Souza"), so each line goes to the correct person.
- **`redact`** on all personal talk (long greetings, health, family, life outside work). Each rule acts inside **one** `HH:MM:SS` block: `from` is a piece of the first line to hide, `to` a piece of the last one, and `note` says what was removed (`"[saudações e conversa pessoal omitidas]"`). Talk that crosses blocks takes one rule per block. `canvas_validate` warns when it does not find the passage.
- **Automatic notes** of the meeting, if they exist: only to audit (`method.md`, section 6).
- **What the meeting cited:** issues, PRs, docs, code. Open each one (`method.md`, section 2).

## What to extract

| What | How to recognize it | Where it goes |
| --- | --- | --- |
| decision | explicit acceptance; record the words ("Totally agreeing" is strong, a "Yeah" is weak) | `decisions`: `when` with the time, `owner`, refs; a weak "Yeah" is `implicit`, a reversal is `superseded_by` |
| working agreement | a rule for how the team will work | `list` style `squares` |
| proposal | someone suggested it, nobody accepted it | `decisions` with status `open` or `recommended`, and your `pick` |
| postponed | "depois", "não agora", "later", "next cycle" | `chips` |
| action | "I'll", "can you", "vou", "fica comigo"; owner and deadline as they were said | `actions` (one per canvas) |
| action without owner | something that must happen and nobody took | `actions` with owner `none`: often the most important finding |
| open question | nobody answered, or "a gente vê amanhã" (we'll see tomorrow) | `stickies` numbered `Q`, with `pick` and `foot: "destrava: ..."` |
| contradiction | the same person says two things at different times | `risks` with the two refs |
| line that defines the subject | literal, short, in the original language | `quotes` |

A stated deadline becomes an absolute date ("amanhã" in a meeting on 01/12 becomes `02/12`). `deadline: true` marks an outside deadline (client, event).

## Typical frames

Choose by what happened. A short stand-up fits in 6 to 8 frames. In reading order:

| Frame | Question it answers | Blocks |
| --- | --- | --- |
| Summary | what is the thesis? | `hero`: title with `==highlight==`, chips (date, duration, people, project, "status lido às HH:MM"), 3 to 5 points, `counters` to the deadlines |
| The next outside event | what arrives and what does not arrive by then? | `columns`: `list` checks (works today / does not arrive), `callout` red for a question without owner, ready `message` |
| Decision queue | what waits for whom? | `stickies` grouped by urgency ("esta semana", "pode esperar"), with `pick` |
| Critical path | what unblocks what? | `flow` (tone `crit` on the blocker, `done` on what shipped), plus `cards` (forces, recommendation, blockers) |
| Timeline | what happens when? | `timeline` with `ranges` (cycle, project) and `big` on the milestones |
| Actionables | who does what by when? | `actions` with `owners`, `due`, and time refs |
| Decisions | what was decided, agreed, proposed, and postponed? | `decisions` (decided, open, superseded), `list` squares for agreements, plus `chips` |
| Numbers | which data point changes the conversation? | `stats` or `bars`, plus `callout` |
| Tracker × repository | does the state match what was said? | `table` with status and a Δ column, plus `risks` with label `Δ` |
| Risks | what can go wrong and how to defuse it? | `risks` with `cols: 2` and `defuse` |
| Quote board | what defines the week? | `quotes` with owner and refs |
| Notes audit | did the automatic notes get it right? | `table` (`method.md`, section 6) |
| Blind extraction and glossary | does an independent reading match? | `risks` with labels, plus `chips` for the corrections |
| Message | what is the next text to send? | `message`, and the frame with `badge: "não enviada"` |
| Who is who | who is each one? | `people`, with `minor: true` for client and third party |

## Starting layout

A stand-up with 15 frames looked good in 5 rows, gap 150, with the wide frame of each row next to narrow frames:

```json
"layout": { "gap": 150, "rows": [
  ["summary", "event", "queue", "message"],
  ["timeline", "path", "people"],
  ["actions", "decisions", "architecture"],
  ["numbers", "state", "risks"],
  ["quotes", "audit", "blind"]
] }
```

## Ready message

When someone owes answers, the canvas delivers the text:

- in the language of the recipient, in Daniel's voice (`/home/danielhe4rt/anyhow/WRITING.md`);
- each question with his choice, so one word is enough;
- a deadline for silence ("se não ouvir até o stand-up de amanhã, vou com a minha escolha");
- the action "send the message" in `actions`, with owner and date.
