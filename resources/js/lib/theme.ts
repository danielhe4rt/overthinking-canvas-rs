import { useSyncExternalStore } from 'react';

function subscribe(onChange: () => void) {
    window.addEventListener('oc:theme', onChange);

    return () => window.removeEventListener('oc:theme', onChange);
}

const isDark = () => document.documentElement.dataset.theme === 'dark';
const choice = (): ThemeChoice => window.ocTheme?.choice() ?? 'system';

export function useTheme() {
    return {
        dark: useSyncExternalStore(subscribe, isDark, () => false),
        choice: useSyncExternalStore<ThemeChoice>(subscribe, choice, () => 'system'),
        choose: (next: ThemeChoice) => window.ocTheme?.set(next),
    };
}
