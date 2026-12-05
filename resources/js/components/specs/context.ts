import { createContext, useContext } from 'react';

import type { Module } from '@/lib/specs';
import type { Decisions, Evidence, OutReason, Spec, SpecShowProps, Verdict } from '@/types/specs';

export type View = 'review' | 'scope' | 'repo' | 'timeline';

export type EvidenceTarget = { evidence: Evidence; anchor: string; note: string | null; subject: string };

export type SpecsPage = SpecShowProps & {
    decisions: Decisions;
    specs: Spec[];
    modules: Module[];
    toggleVerdict: (anchor: string, verdict: Verdict) => void;
    setReason: (anchor: string, reason: OutReason) => void;
    setNote: (anchor: string, note: string) => void;
    accept: (anchor: string) => void;
    openSpec: (id: string, target?: string) => void;
    openFile: (path: string) => void;
    openEvidence: (target: EvidenceTarget) => void;
    copyAnchor: (anchor: string) => void;
};

export const SpecsContext = createContext<SpecsPage | null>(null);

export function useSpecs(): SpecsPage {
    const page = useContext(SpecsContext);

    if (!page) {
        throw new Error('useSpecs needs the Specs/Show page.');
    }

    return page;
}

const avatarColors = [
    'var(--color-blue)',
    'var(--color-red)',
    'var(--color-mint-ink)',
    'var(--color-yellow-ink)',
    'var(--color-ink-2)',
];

export function roleColor(name: string, roles: { name: string }[]): string {
    let index = roles.findIndex((role) => role.name === name);

    if (index < 0) {
        index = 0;
        for (let position = 0; position < name.length; position++) {
            index += name.charCodeAt(position);
        }
    }

    return avatarColors[index % avatarColors.length];
}

export const evidenceLabel = (evidence: Evidence) =>
    evidence.line === null ? evidence.path : `${evidence.path}:${evidence.line}`;
