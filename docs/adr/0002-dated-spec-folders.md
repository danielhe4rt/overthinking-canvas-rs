---
status: accepted
---

# Date each spec folder and keep a history in the spec

## Context

The spec review shows the scope of a product today, but not how it got there. Several specs can enter on one day, a spec changes after it is written, and a verdict changes after a review. Daniel wants a timeline: which days brought which specs, which specs changed, and which days had which decisions.

Laravel migrations solve the same problem for the database: the file name starts with the date, so the folder is the history.

## Decision

- A spec folder is `YYYY_MM_DD_HHMMSS_<feature>`: the local time the spec was created. The spec id (`CNV-01`) stays the anchor, so a renamed folder keeps its decisions.
- A spec stays one living document. A change adds a line to an optional `## History` section, with its date and the scenario and rule ids it touched. A change never makes a new folder.
- A spec written for a feature that already exists takes the date of the commit that shipped the feature.
- The daemon keeps a log of decision changes, because a decision row holds only the current verdict.

## Consequences

- The discovery glob does not change: `**/docs/specs/*/spec.md` matches a dated folder.
- A folder without a date is a warning, not an error, so each repository can adopt the standard one module at a time.
- Two specs created by one commit share a time and sort by name.
- The history is written by hand, so it can miss a change. Git still has the full record.
