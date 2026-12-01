import { Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="paper grid min-h-dvh place-items-center px-6">
            <main className="w-full max-w-md overflow-hidden rounded-frame border border-line-2 bg-card shadow-frame">
                <span aria-hidden="true" className="block h-2 bg-red" />
                <div className="grid gap-3 p-6">
                    <p className="font-mono text-sm font-semibold text-ink-3">{error.status}</p>
                    <h1 className="text-2xl leading-tight font-bold tracking-tight">{error.message}</h1>
                    <Link href="/" className="btn btn-solid mt-2 justify-self-start">
                        Voltar pros canvases
                    </Link>
                </div>
            </main>
        </div>
    );
}
