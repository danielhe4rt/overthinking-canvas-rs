import { usePage } from '@inertiajs/react';

import type { SharedProps, SharedTeam } from '@/types/shared';

export function useShared() {
    return usePage<SharedProps>().props;
}

export function useTeam(): SharedTeam | null {
    return useShared().team;
}

/** Builds a path inside the current team, such as `/t/acme/c/my-canvas`. */
export function useTeamPath() {
    const team = useTeam();

    return (path = '') => (team ? `/t/${team.slug}${path}` : path || '/');
}

export function canManage(team: SharedTeam | null) {
    return team?.role === 'admin' || team?.role === 'owner';
}
