import { useSyncExternalStore } from 'react';

type Theme = 'light' | 'dark';

const current = (): Theme => (document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light');

function subscribe(onChange: () => void) {
    window.addEventListener('oc:theme', onChange);

    return () => window.removeEventListener('oc:theme', onChange);
}

export function useTheme() {
    const theme = useSyncExternalStore<Theme>(subscribe, current, () => 'light');
    const next: Theme = theme === 'dark' ? 'light' : 'dark';

    return { next, toggle: () => window.ocTheme?.set(next) };
}
