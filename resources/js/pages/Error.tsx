import { Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const explanations: Record<number, string> = {
    404: 'This canvas does not exist, or the link has an old slug.',
    403: 'This page is not open to this request.',
};

export default function Error({ error }: Props) {
    const isServerFault = error.status >= 500;
    const explanation =
        explanations[error.status] ?? (isServerFault ? 'The daemon failed. Check its log and try again.' : null);

    return (
        <div className="paper grid min-h-dvh place-items-center px-6">
            <main className="w-full max-w-md overflow-hidden rounded-frame border border-line-2 bg-card shadow-frame">
                <span aria-hidden="true" className={`block h-2 ${isServerFault ? 'bg-red' : 'bg-yellow'}`} />
                <div className="grid gap-3 p-6">
                    <p className="font-mono text-sm font-semibold text-ink-3">{error.status}</p>
                    <h1 className="text-2xl leading-tight font-bold tracking-tight">{error.message}</h1>
                    {explanation && <p className="text-ink-2">{explanation}</p>}
                    <Link href="/" className="btn btn-solid mt-2 justify-self-start">
                        Back to canvases
                    </Link>
                </div>
            </main>
        </div>
    );
}
