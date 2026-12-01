export interface IntakeOptions {
    signal: AbortSignal;
    onImage: (file: File, target: string | null) => void;
    toast: (message: string) => void;
}

const isImage = (file: File) => file.type.startsWith('image/');
const hasFiles = (e: DragEvent) => [...(e.dataTransfer?.types ?? [])].includes('Files');

export function attachIntake(root: HTMLElement, { signal, onImage, toast }: IntakeOptions): void {
    const doc = root.ownerDocument;
    const zone = root.querySelector<HTMLElement>('#dropzone');
    let last: { x: number; y: number } | null = null;
    let depth = 0;
    let lit: HTMLElement | null = null;
    const listen = <E extends Event>(target: EventTarget, type: string, fn: (e: E) => void) =>
        target.addEventListener(type, fn as EventListener, { signal });

    const boardAt = (x: number, y: number) =>
        doc.elementFromPoint(x, y)?.closest<HTMLElement>('#world [data-type="imageboard"]') ?? null;
    const targetAt = (x: number, y: number) => boardAt(x, y)?.dataset.anchor ?? null;

    function light(board: HTMLElement | null) {
        if (board === lit) return;
        lit?.classList.remove('drop-target');
        board?.classList.add('drop-target');
        lit = board;
    }
    function hide() {
        depth = 0;
        if (zone) zone.hidden = true;
        light(null);
    }

    listen<PointerEvent>(root, 'pointermove', (e) => {
        last = { x: e.clientX, y: e.clientY };
    });

    listen<ClipboardEvent>(doc, 'paste', (e) => {
        const element = e.target instanceof Element ? e.target : null;
        if (element?.closest('input,textarea,[contenteditable]')) return;
        const file = [...(e.clipboardData?.files ?? [])].find(isImage);
        if (!file) return;
        e.preventDefault();
        onImage(file, last ? targetAt(last.x, last.y) : null);
    });

    listen<DragEvent>(root, 'dragenter', (e) => {
        if (!hasFiles(e)) return;
        e.preventDefault();
        depth += 1;
        if (zone) zone.hidden = false;
    });
    listen<DragEvent>(root, 'dragover', (e) => {
        if (!hasFiles(e)) return;
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
        if (zone) zone.hidden = false;
        light(boardAt(e.clientX, e.clientY));
    });
    listen<DragEvent>(root, 'dragleave', (e) => {
        if (!hasFiles(e)) return;
        depth = Math.max(0, depth - 1);
        if (depth === 0 || e.relatedTarget === null) hide();
    });
    listen<DragEvent>(root, 'drop', (e) => {
        if (!hasFiles(e)) return;
        e.preventDefault();
        const target = targetAt(e.clientX, e.clientY);
        hide();
        const files = [...(e.dataTransfer?.files ?? [])];
        const images = files.filter(isImage);
        if (!images.length) {
            toast('Images only: png, jpg, gif, or webp');
            return;
        }
        images.forEach((file) => onImage(file, target));
    });
}
