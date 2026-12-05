import { Link } from '@inertiajs/react';
import { useTeamPath } from '@/lib/team';

type Section = 'canvases' | 'questions' | 'specs';

export default function SectionNav({ current, openQuestions }: { current: Section; openQuestions?: number }) {
    const teamPath = useTeamPath();
    const pageFor = (section: Section) => (section === current ? 'page' : undefined);

    return (
        <nav className="pill h-11 gap-0.5 p-1" aria-label="Sections">
            <Link href={teamPath()} className="btn" aria-current={pageFor('canvases')}>
                Canvases
            </Link>
            <Link href={teamPath('/questions')} className="btn gap-2" aria-current={pageFor('questions')}>
                Questions
                {openQuestions !== undefined && (
                    <span className={openQuestions > 0 ? 'st st-open' : 'st st-none'}>
                        {openQuestions}
                        <span className="sr-only"> open</span>
                    </span>
                )}
            </Link>
            <Link href={teamPath('/specs')} className="btn" aria-current={pageFor('specs')}>
                Specs
            </Link>
        </nav>
    );
}
