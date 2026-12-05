import type { Token, TokenKind } from '@/lib/specs';
import type { Coverage } from '@/types/specs';

const tokenClass: Record<TokenKind, string> = {
    kw: 'sp-kw',
    str: 'sp-str',
    tag: 'sp-tag',
    dim: 'sp-dim',
    key: 'sp-key',
    h: 'sp-hd',
    id: 'sp-id',
    code: 'sp-note',
    in: 'sp-in',
    backlog: 'sp-backlog',
    out: 'sp-out',
};

export function Tokens({ tokens }: { tokens: Token[] }) {
    return tokens.map((token, index) =>
        token.kind ? (
            <span key={index} className={tokenClass[token.kind]}>
                {token.text}
            </span>
        ) : (
            token.text
        ),
    );
}

export function CodeLines({
    lines,
    start = 1,
    isHit = () => false,
}: {
    lines: Token[][];
    start?: number;
    isHit?: (line: number) => boolean;
}) {
    return (
        <pre className="sp-code">
            {lines.map((tokens, index) => {
                const number = start + index;

                return (
                    <span key={number} className={`sp-ln ${isHit(number) ? 'is-hit' : ''}`}>
                        <i>{number}</i>
                        <Tokens tokens={tokens} />
                    </span>
                );
            })}
        </pre>
    );
}

export function Bar({ counts }: { counts: { in: number; doubt: number; out: number; total: number } }) {
    const scale = (value: number) => ({ transform: `scaleX(${counts.total ? value / counts.total : 0})` });

    return (
        <div className="sp-bar" aria-hidden="true">
            <i className="sp-b-out" style={scale(counts.in + counts.doubt + counts.out)} />
            <i className="sp-b-doubt" style={scale(counts.in + counts.doubt)} />
            <i className="sp-b-in" style={scale(counts.in)} />
        </div>
    );
}

export function CoveragePill({ status, label }: { status: Coverage | null; label?: string }) {
    return <span className={`sp-cov ${status ? `is-${status}` : ''}`}>{label ?? status ?? 'not checked'}</span>;
}
