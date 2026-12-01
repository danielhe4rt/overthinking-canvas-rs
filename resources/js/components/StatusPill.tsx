import type { QuestionStatus } from '@/types/canvas';

export const statusLabel: Record<QuestionStatus, string> = {
    open: 'open',
    answered: 'answered',
    resolved: 'resolved',
};

export default function StatusPill({ status }: { status: QuestionStatus }) {
    return <span className={`st st-${status}`}>{statusLabel[status]}</span>;
}
