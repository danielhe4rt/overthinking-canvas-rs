import { useEffect, useMemo, useState } from 'react';

import { plural } from '@/components/format';
import { CodeLines } from '@/components/specs/Code';
import { useSpecs } from '@/components/specs/context';
import {
    buildTree,
    featureMap,
    featurePath,
    fileLines,
    highlightFeatureLine,
    highlightMarkdown,
    type LineMap,
    rolesMdMap,
    specMdMap,
    type Token,
    type TreeNode,
} from '@/lib/specs';
import type { Spec } from '@/types/specs';

export const rolesPath = 'docs/specs/roles.md';

type FileDoc = { tokens: Token[][]; map: LineMap[]; spec: Spec | null };

const specMdPath = (spec: Spec) => `${spec.folder.replace(/\/$/, '')}/spec.md`;

function ancestors(path: string): string[] {
    const parts = path.split('/');

    return parts.slice(0, -1).map((_, index) => parts.slice(0, index + 1).join('/'));
}

export default function Repository({ file, current }: { file: string | null; current: Spec | null }) {
    const { specs, check, repo, modules, freeze, openSpec, openFile } = useSpecs();

    const paths = useMemo(
        () => [
            ...(check.roles_md !== null ? [rolesPath] : []),
            ...specs.flatMap((spec) => [specMdPath(spec), featurePath(spec)]),
        ],
        [specs, check.roles_md],
    );
    const tree = useMemo(() => buildTree(paths), [paths]);
    const specFolders = useMemo(() => new Set(specs.map((spec) => spec.folder.replace(/\/$/, ''))), [specs]);
    const selected = file && paths.includes(file) ? file : current ? specMdPath(current) : (paths[0] ?? null);

    const [open, setOpen] = useState<Set<string>>(() => {
        const dirs = new Set(paths.flatMap(ancestors).filter((dir) => !specFolders.has(dir)));

        return new Set([...dirs, ...(selected ? ancestors(selected) : [])]);
    });
    const [hit, setHit] = useState<LineMap | null>(null);

    useEffect(() => {
        if (selected) {
            setOpen((dirs) => new Set([...dirs, ...ancestors(selected)]));
        }
        setHit(null);
    }, [selected]);

    const doc = useMemo((): FileDoc | null => {
        if (!selected) return null;

        if (selected === rolesPath) {
            const lines = fileLines(check.roles_md ?? '');

            return { tokens: highlightMarkdown(lines), map: rolesMdMap(lines), spec: null };
        }

        const spec = specs.find(
            (candidate) => selected === specMdPath(candidate) || selected === featurePath(candidate),
        );

        if (!spec) return null;

        if (selected.endsWith('/spec.md')) {
            const lines = fileLines(spec.files.spec_md);

            return { tokens: highlightMarkdown(lines), map: specMdMap(lines), spec };
        }

        const lines = fileLines(spec.files.feature);
        const releases = freeze ? [freeze.release] : [];

        return {
            tokens: lines.map((line) => highlightFeatureLine(line, releases)),
            map: featureMap(lines),
            spec,
        };
    }, [selected, specs, check.roles_md, freeze]);

    function toggle(dir: string) {
        setOpen((dirs) => {
            const next = new Set(dirs);

            if (next.has(dir)) next.delete(dir);
            else next.add(dir);

            return next;
        });
    }

    function openPart(part: LineMap) {
        const spec = doc?.spec ?? current ?? specs[0];

        if (spec) openSpec(spec.id, part.target);
    }

    function renderNode(node: TreeNode, depth: number) {
        const indent = { paddingLeft: 8 + depth * 14 };

        if (node.file) {
            return (
                <button
                    key={node.path}
                    type="button"
                    className="sp-node is-spec"
                    style={indent}
                    aria-current={node.path === selected}
                    onClick={() => openFile(node.path)}
                >
                    <span className="sp-node-name" title={node.name}>
                        {node.name}
                    </span>
                </button>
            );
        }

        const expanded = open.has(node.path);

        return (
            <div key={node.path} role="group">
                <button
                    type="button"
                    className="sp-node is-dir"
                    style={indent}
                    aria-expanded={expanded}
                    onClick={() => toggle(node.path)}
                >
                    <span className="sp-chev" aria-hidden="true">
                        ›
                    </span>
                    <span className="sp-node-name" title={`${node.name}/`}>
                        {node.name}/
                    </span>
                </button>
                {expanded && node.children.map((child) => renderNode(child, depth + 1))}
            </div>
        );
    }

    return (
        <div className="sp-repo-grid">
            <nav className="sp-card sp-tree scroll-thin" aria-label="Files">
                <div className="sp-node is-dir">
                    <span className="sp-chev" aria-hidden="true" />
                    {repo}/
                </div>
                {tree.map((node) => renderNode(node, 1))}
            </nav>

            <div className="sp-card sp-viewer">
                <div className="sp-viewer-h">
                    <span>{selected ?? 'No file'}</span>
                    <span className="flex-1" />
                    <span className="shrink-0">
                        {repo} @ {check.commit}
                    </span>
                </div>
                {doc ? (
                    <CodeLines lines={doc.tokens} isHit={(line) => !!hit && line >= hit.from && line <= hit.to} />
                ) : (
                    <div className="sp-placeholder">This check has no spec files.</div>
                )}
            </div>

            <div className="sp-maps">
                <div className="sp-lbl">Where each part shows up</div>
                {doc && doc.map.length > 0 ? (
                    doc.map.map((part) => (
                        <button
                            key={`${part.from}-${part.label}`}
                            type="button"
                            className="sp-map"
                            onMouseEnter={() => setHit(part)}
                            onMouseLeave={() => setHit(null)}
                            onFocus={() => setHit(part)}
                            onBlur={() => setHit(null)}
                            onClick={() => openPart(part)}
                        >
                            <code>
                                L{part.from}-{part.to}
                            </code>
                            <span>
                                <b>{part.label}</b>
                                {doc.spec ? 'Open in Review' : 'Shown in each spec'}
                            </span>
                        </button>
                    ))
                ) : (
                    <p className="sp-hint">Pick spec.md, scenarios.feature or roles.md.</p>
                )}
                <div className="sp-glob">
                    Discovery is one glob:
                    <code>**/docs/specs/*/spec.md</code>
                    {plural(specs.length, 'spec', 'specs')} in {plural(modules.length, 'module', 'modules')}. A spec
                    folder always has spec.md and scenarios.feature.
                </div>
            </div>
        </div>
    );
}
