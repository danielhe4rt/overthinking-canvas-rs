import { Link, useRemember } from '@inertiajs/react';

import AccountMenu from '@/components/AccountMenu';
import Brand from '@/components/Brand';
import { plural, searchable } from '@/components/format';
import SearchField from '@/components/SearchField';
import SectionNav from '@/components/SectionNav';
import TeamSwitcher from '@/components/TeamSwitcher';
import TimeAgo from '@/components/TimeAgo';
import PaperLayout from '@/layouts/PaperLayout';
import { useTeamPath } from '@/lib/team';
import type { SpecIndexProps, SpecProductSummary } from '@/types/specs';

function productText(product: SpecProductSummary) {
    return searchable(product.name, product.slug, ...product.repos.map((repo) => repo.repo));
}

export default function Index({ products }: SpecIndexProps) {
    const [query, setQuery] = useRemember('', 'specs.query');
    const terms = searchable(query).split(/\s+/).filter(Boolean);
    const visible = products.filter((product) => terms.every((term) => productText(product).includes(term)));

    const bar = (
        <>
            <div className="pill h-11">
                <Brand note={plural(products.length, 'product', 'products')} />
            </div>
            <TeamSwitcher />
            {products.length > 0 && (
                <SearchField value={query} onChange={setQuery} label="Search products" placeholder="Search products" />
            )}
            <span className="flex-1" />
            <SectionNav current="specs" />
            <AccountMenu />
        </>
    );

    return (
        <PaperLayout bar={bar}>
            <h1 className="text-4xl font-extrabold tracking-tight">Specs</h1>

            {products.length === 0 ? (
                <EmptyState />
            ) : visible.length === 0 ? (
                <div className="mt-16 text-center">
                    <p className="text-xl font-bold tracking-tight">Nothing matches this search.</p>
                    <button type="button" className="btn btn-solid mt-4" onClick={() => setQuery('')}>
                        Clear search
                    </button>
                </div>
            ) : (
                <ul className="mt-8 grid grid-cols-[repeat(auto-fill,minmax(min(100%,320px),1fr))] gap-6">
                    {visible.map((product) => (
                        <li key={product.slug} className="flex">
                            <ProductCard product={product} />
                        </li>
                    ))}
                </ul>
            )}
        </PaperLayout>
    );
}

function ProductCard({ product }: { product: SpecProductSummary }) {
    const teamPath = useTeamPath();
    const progress = product.scenarios > 0 ? product.decided / product.scenarios : 0;

    return (
        <Link
            href={teamPath(`/specs/${product.slug}`)}
            className="flex w-full flex-col overflow-hidden rounded-frame border border-line-2 bg-card shadow-frame transition-[box-shadow,scale] duration-150 ease-out hover:shadow-lift motion-safe:active:scale-[0.99]"
        >
            <span className="relative block h-2 shrink-0 overflow-hidden bg-line" aria-hidden="true">
                <span
                    className="absolute inset-0 origin-left bg-mint transition-transform duration-300 ease-out"
                    style={{ transform: `scaleX(${progress})` }}
                />
            </span>
            <span className="flex flex-1 flex-col gap-3 p-5">
                <span className="flex items-baseline justify-between gap-3">
                    <span className="text-lg leading-tight font-bold tracking-tight text-pretty">{product.name}</span>
                    <span className="shrink-0 font-mono text-xs text-ink-3">{product.slug}</span>
                </span>

                <span className="grid gap-1.5">
                    {product.repos.map((repo) => (
                        <span key={repo.repo} className="flex flex-wrap items-baseline gap-x-2 text-sm">
                            <span className="chip">{repo.repo}</span>
                            <span className="font-mono text-[11px] text-ink-3">@ {repo.commit.slice(0, 7)}</span>
                            <TimeAgo value={repo.checked_at} className="ml-auto text-xs text-ink-3" />
                        </span>
                    ))}
                </span>

                <span className="mt-auto flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-line pt-3">
                    <span className="font-mono text-[11px] text-ink-3">
                        {[
                            plural(product.specs, 'spec', 'specs'),
                            plural(product.scenarios, 'scenario', 'scenarios'),
                            `${product.decided}/${product.scenarios} decided`,
                        ].join(' · ')}
                    </span>
                    {product.doubts > 0 && (
                        <span className="st st-open ml-auto">{plural(product.doubts, 'doubt', 'doubts')}</span>
                    )}
                </span>
            </span>
        </Link>
    );
}

function EmptyState() {
    return (
        <section className="mx-auto mt-[12vh] max-w-lg text-center">
            <h2 className="text-3xl font-extrabold tracking-tight">No specs yet.</h2>
            <p className="mt-3 text-ink-2">Ask the agent in Claude Code:</p>
            <p className="mt-3 -rotate-1 font-hand text-4xl leading-tight font-bold">“run the spec check”</p>
            <p className="mt-6 text-sm text-ink-3">
                The agent reads docs/specs in the repository, checks the code and sends the result here.
            </p>
        </section>
    );
}
