export type Role = 'member' | 'admin' | 'owner';

export type SharedUser = { id: number; name: string; email: string };

export type SharedTeam = { slug: string; name: string; personal: boolean; role: Role };

export type SharedProps = {
    name: string;
    status: string | null;
    auth: { user: SharedUser | null };
    teams: SharedTeam[];
    team: SharedTeam | null;
};

export type Flash = {
    toast?: string;
    error?: string;
    invite?: { email: string; link: string; emailed: boolean };
    token?: { name: string; plain: string };
};
