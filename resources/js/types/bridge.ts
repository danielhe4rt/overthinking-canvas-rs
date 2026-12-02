export type Badges = Record<string, number>;

export type CanvasMessage =
    | { source: 'oc-canvas'; type: 'ready'; slug: string; version: number }
    | { source: 'oc-canvas'; type: 'ask'; anchor: string; label: string; frame_id: string }
    | {
          source: 'oc-canvas';
          type: 'detail';
          anchor: string;
          label: string;
          frame_id: string;
          title: string;
          body: string;
          refs: string;
      }
    | { source: 'oc-canvas'; type: 'open'; anchor: string }
    | { source: 'oc-canvas'; type: 'image'; file: Blob; target: string | null }
    | { source: 'oc-canvas'; type: 'picked'; anchor: string; label: string; frame_id: string }
    | { source: 'oc-canvas'; type: 'pick-cancel' };

export type HostMessage =
    | { source: 'oc-host'; type: 'badges'; badges: Badges }
    | { source: 'oc-host'; type: 'focus'; anchor: string }
    | { source: 'oc-host'; type: 'transcript'; ts: string }
    | { source: 'oc-host'; type: 'pick' }
    | { source: 'oc-host'; type: 'pick-cancel' };
