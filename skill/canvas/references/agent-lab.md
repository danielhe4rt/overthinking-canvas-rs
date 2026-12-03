# Agent lab

`agentlab` tests an agent that mixes LLM calls and the Decisions API. It replays recordings: you run the models outside, and the lab stores what happened. No key and no model live in the daemon.

```text
 run the agent        canvas_lab_append         canvas v(n+1)           reader
 on each case   ────► { lab, add, note } ────►  one history entry ────► phone, path, cutoffs,
 (outside)            cases, runs, variants     nothing is lost         scoreboard, history
```

## Parts

| Part | What it is |
| --- | --- |
| `id` | Never change it: the history follows it. |
| `columns` | The fields of one output row. |
| `cutoffs` | Thresholds, 0 to 100. The reader moves them and the decision changes. |
| `variants` | One version of the agent: `prompt` (the real text) and the `cutoffs` it obeys. |
| `cases` | What the person sends, the `context` the agent receives, and `expected`, the answer key. |
| `runs` | One recording per case and variant: `steps` (each call, in order), `rows` (with `signals` by cutoff id), `asks`, `reply`. |

## How a case is scored

1. A row with a signal below a cutoff of its variant is held and becomes a question. The other rows are written.
2. The case is right when the written rows match `expected.rows` one to one, and the agent asks exactly when `expected.ask` is true (default false).
3. A row of the key checks only the columns it names. `8` and `"8.0"` are the same.
4. A case without `expected` or without a run does not count.

## Add

Publish the block once with `canvas_publish`. Then use `canvas_lab_append { slug, lab, add, note, base_version? }`.

- One subject per call: the `note` is what Daniel reads in the history ("case: two services", "prompt r7: ask when the hour is missing").
- An item with an id that exists is replaced (a run by case and variant). The old value stays in the history.
- The call removes nothing. To remove, publish the document again.
- A new prompt needs new runs. Send both in the same call. Until then the lab shows "old recordings".
- Do not change a cutoff and a prompt in the same call: the history could not tell which one moved the score.
- Record what came back. Never write a row, a score, or a time by hand. What you invented goes in `note`.

## Privacy

Prompts and messages are client content. The exported HTML carries the current version of the lab, with its prompts. It carries the history only with `export_history: true`.

Frame `width`: 1400 or more.
