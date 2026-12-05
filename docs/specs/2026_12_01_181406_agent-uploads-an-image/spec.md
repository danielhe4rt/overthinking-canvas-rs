---
id: AST-01
title: Agent uploads an image
module: assets
roles: [Agent]
depends_on: [AST-06]
---

## Why
An image board needs images with a public URL and a known size. The agent has screenshots and diagrams on disk, but a canvas document only holds JSON. Without an upload tool, the agent cannot put an image on a canvas, and the same file goes up many times.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Upload a png, jpeg, gif or webp image and get its URL, width and height | Change a canvas with this tool |
| Agent | Send a file path when it runs on the same machine as the daemon | Send a path when it is a remote agent |

## Rules
- **RN-01** The image type comes from the bytes, never from the file name. Only png, jpeg, gif and webp are taken.
- **RN-02** An image is at most 20 MB from a path and at most 10 MB as base64 data.
- **RN-03** The same bytes in the same team return the stored image with `reused: true`, without a new upload.
- **RN-04** The result has `url`, `width`, `height`, `sha256` and `reused`. Width and height come from the bytes.
- **RN-05** The upload changes no canvas. The agent puts the item in an `imageboard` and publishes.
- **RN-06** A local agent sends an absolute path to a file that exists, or base64 `data`. A remote agent sends only base64 `data` and `filename`.
- **RN-07** A WaifuVault failure comes back as a readable reason, and nothing is stored.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant M as MCP canvas_upload_image
  participant U as Image upload
  participant D as Database
  participant W as WaifuVault
  A->>M: path or base64 data
  M->>U: bytes and file name
  U->>U: check type and size from the bytes
  U->>D: find the sha256 in the team
  alt already stored
    D-->>U: stored image
    U-->>A: url, width, height, reused true
  else new image
    U->>W: PUT multipart field file
    W-->>U: url and token
    U->>D: store the image, uploaded_by agent
    U-->>A: url, width, height, reused false
  end
```

## Out of scope
- How the image board draws the image. The engine owns it.
- The `points_to` checks when a document is validated. Publishing owns them.
- Deleting an image from WaifuVault.
