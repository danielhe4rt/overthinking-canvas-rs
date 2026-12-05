import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import type { Decision, Decisions, OutReason, SpecShowProps, Verdict } from '@/types/specs';

const noteDelay = 600;

/**
 * The decisions of a product, changed on screen at once and saved in the background.
 * The page follows the server again when nothing is waiting to be saved.
 */
export function useDecisions(server: Decisions, url: string, onError: (message: string) => void) {
    const [decisions, setDecisions] = useState(server);
    const latest = useRef(server);
    const local = useRef(server);
    const pending = useRef(0);
    const timers = useRef(new Map<string, number>());

    const isIdle = () => pending.current === 0 && timers.current.size === 0;

    useEffect(() => {
        latest.current = server;
        if (isIdle()) {
            local.current = server;
            setDecisions(server);
        }
    }, [server]);

    useEffect(() => {
        const waiting = timers.current;

        return () => waiting.forEach((timer) => window.clearTimeout(timer));
    }, []);

    function apply(anchor: string, decision: Decision | null) {
        const next = { ...local.current };

        if (decision) next[anchor] = decision;
        else delete next[anchor];

        local.current = next;
        setDecisions(next);
    }

    function send(anchor: string) {
        const decision = local.current[anchor] ?? null;

        pending.current++;
        router.post(
            url,
            {
                anchor,
                verdict: decision?.verdict ?? null,
                reason: decision?.verdict === 'out' ? decision.reason : null,
                note: decision?.note || null,
            },
            {
                async: true,
                preserveScroll: true,
                preserveState: true,
                onSuccess: (page) => {
                    latest.current = (page.props as unknown as SpecShowProps).decisions ?? latest.current;
                },
                onError: (errors) => onError(Object.values(errors)[0] ?? `${anchor} was not saved.`),
                onNetworkError: () => onError(`${anchor} was not saved. Check the connection.`),
                onFinish: () => {
                    pending.current--;
                    if (isIdle()) {
                        local.current = latest.current;
                        setDecisions(latest.current);
                    }
                },
            },
        );
    }

    function flush(anchor: string) {
        const timer = timers.current.get(anchor);

        if (timer !== undefined) {
            window.clearTimeout(timer);
            timers.current.delete(anchor);
        }
    }

    /** Sets a verdict, or clears it when it is the current one. */
    function toggleVerdict(anchor: string, verdict: Verdict) {
        const current = local.current[anchor];

        flush(anchor);

        if (current?.verdict === verdict) {
            apply(anchor, null);
        } else {
            apply(anchor, {
                verdict,
                reason: verdict === 'out' ? (current?.reason ?? 'backlog') : null,
                note: current?.note ?? null,
                answer: null,
                answered_at: null,
            });
        }

        send(anchor);
    }

    function setReason(anchor: string, reason: OutReason) {
        const current = local.current[anchor];

        if (current?.verdict !== 'out' || current.reason === reason) return;

        flush(anchor);
        apply(anchor, { ...current, reason });
        send(anchor);
    }

    function setNote(anchor: string, note: string) {
        const current = local.current[anchor];

        if (!current) return;

        apply(anchor, { ...current, note });
        flush(anchor);
        timers.current.set(
            anchor,
            window.setTimeout(() => {
                timers.current.delete(anchor);
                send(anchor);
            }, noteDelay),
        );
    }

    /** Takes the agent's answer: the doubt becomes In and keeps its note. */
    function accept(anchor: string) {
        const current = local.current[anchor];

        flush(anchor);
        apply(anchor, { verdict: 'in', reason: null, note: current?.note ?? null, answer: null, answered_at: null });
        send(anchor);
    }

    return { decisions, toggleVerdict, setReason, setNote, accept };
}
