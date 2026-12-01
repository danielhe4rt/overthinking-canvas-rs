import type { QuestionStatus } from '@/types/canvas';

export const statusLabel: Record<QuestionStatus, string> = {
    open: 'aberta',
    answered: 'respondida',
    resolved: 'resolvida',
};

export default function StatusPill({ status }: { status: QuestionStatus }) {
    return <span className={`st st-${status}`}>{statusLabel[status]}</span>;
}
