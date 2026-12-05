---
id: ENG-09
title: Navigate the canvas
module: engine
roles: [Member]
depends_on: [ENG-01]
---

## Why
A canvas has 10 to 20 frames on an infinite paper. The reader needs to see the whole, fly to one frame, follow the order the agent chose, and read on a phone. Pan, zoom, an index, a minimap, a tour and a reading mode do this. Without them, a large canvas is a wall of small text.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Pan, zoom, jump to a frame, present the tour, switch to reading mode, and move frames on their own screen | Save a frame position into the document |

## Rules
- **RN-01** A drag on the paper or a wheel pans; Ctrl+wheel, a pinch, the + and - buttons and the + and - keys zoom between 5% and 250%, and the zoom label shows the percent.
- **RN-02** Overview, F or 0 fits every frame on the screen. A double-click on a frame focuses it; a double-click on the paper zooms in.
- **RN-03** The index lists every frame with its number and title, and a click flies to it. It is open on wide screens and closed at 760 px or less.
- **RN-04** The minimap draws every frame with its band color and the visible area as a red box; a click or a drag on it moves the camera there.
- **RN-05** Present, or T, starts the tour from `tour` or, without it, in frame order. Right arrow, Space and PageDown go forward, left arrow and PageUp go back, both wrap around, and Esc or T stops it. A tour stop with an unknown frame gives the warning `tour: frame "<id>" does not exist`.
- **RN-06** Reading mode shows the frames as one column in tour order, then the other frames. It is the default at 760 px or less, and the choice is saved per canvas.
- **RN-07** A drag on a frame header moves the frame on this screen, saved per canvas; Reset layout puts every frame back and says "Original layout restored". Saved positions are dropped when the frame ids or widths change.

## Flow
### State
```mermaid
stateDiagram-v2
  [*] --> canvas_mode: wide screen
  [*] --> reading_mode: 760 px or less
  canvas_mode --> reading_mode: Reading mode
  reading_mode --> canvas_mode: Canvas mode
  canvas_mode --> touring: Present or T
  touring --> touring: next or previous stop
  touring --> canvas_mode: Esc or T
  touring --> reading_mode: Reading mode
```

### Flow
```mermaid
flowchart TD
  U["Reader input"] --> W{"Kind"}
  W -- "drag or wheel" --> PAN["pan the camera"]
  W -- "Ctrl+wheel, pinch, + or -" --> Z["zoom, clamped 5% to 250%"]
  W -- "F, 0 or Overview" --> FIT["fit all frames"]
  W -- "index or minimap" --> FLY["fly to the frame or spot"]
  PAN --> MM["redraw minimap"]
  Z --> MM
  FIT --> MM
  FLY --> MM
```

## Out of scope
- Saving a frame position into a new version. Moved frames stay in this browser.
- The check report on overlaps and cut labels (ENG-01).
