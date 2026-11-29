import { invoke } from "@tauri-apps/api/core";

export interface UserAccount {
    id: string;
    username: string;
    email: string | null;
    display_name: string;
    role_id: string;
    role: string;
    is_active: number;
    created_at_ts: number;
    created_at_readable: string;
}

export interface RoleItem {
    id: string;
    key_name: string;
    name: string;
    role_access: string[];
    description: string | null;
}

export const DEFAULT_ROLE_ID = "dXNlcg"; // Base64("user")

const AVATAR_COLORS = [
    "#d6b997",
    "#8eb8a6",
    "#9bb4d0",
    "#cfa3b8",
    "#b8b2d8",
    "#c7c196"
];

export function getInitials(name: string): string {
    return (
        name
            .split(" ")
            .filter(Boolean)
            .map((part) => part[0])
            .join("")
            .toUpperCase()
            .slice(0, 2) || "?"
    );
}

export function getAvatarColor(seed: string): string {
    let hash = 0;
    for (let i = 0; i < seed.length; i++) {
        hash = seed.charCodeAt(i) + ((hash << 5) - hash);
    }
    return AVATAR_COLORS[Math.abs(hash) % AVATAR_COLORS.length];
}

export function decodeBase64Key(encoded: string): string {
    try {
        const base64 = encoded.replace(/-/g, "+").replace(/_/g, "/");
        return atob(base64).trim().toLowerCase();
    } catch {
        return "";
    }
}

class AccountsStore {
    users = $state<UserAccount[]>([]);
    roles = $state<RoleItem[]>([]);
    loading = $state(true);
    initialized = $state(false);

    activeUser = $derived<UserAccount | null>(
        this.users.find((u) => u.is_active === 1) ?? this.users[0] ?? null
    );

    activeRole = $derived<RoleItem | null>(
        this.roles.find((r) => r.id === this.activeUser?.role_id) ?? null
    );

    allowedWorkspaceIds = $derived<string[]>(
        this.activeRole
            ? this.activeRole.role_access.map(decodeBase64Key).filter(Boolean)
            : []
    );

    async init(force = false) {
        if (this.initialized && !force) return;
        this.loading = true;

        try {
            const [fetchedUsers, fetchedRoles] = await Promise.all([
                invoke<UserAccount[]>("get_users"),
                invoke<RoleItem[]>("get_roles")
            ]);
            this.users = fetchedUsers;
            this.roles = fetchedRoles;
            this.initialized = true;
        } catch (err) {
            console.error("Failed to fetch accounts from SQLite:", err);
        } finally {
            this.loading = false;
        }
    }

    async createAccount(payload: {
        username: string;
        displayName: string;
        roleId: string;
        createdAtTs: number;
        createdAtReadable: string;
    }): Promise<UserAccount> {
        const created = await invoke<UserAccount>("add_user", {
            username: payload.username,
            displayName: payload.displayName,
            roleId: payload.roleId || DEFAULT_ROLE_ID,
            createdAtTs: payload.createdAtTs,
            createdAtReadable: payload.createdAtReadable
        });

        this.users = [...this.users, created];
        return created;
    }

    async switchAccount(userId: string): Promise<void> {
        await invoke("switch_active_user", { userId });
        this.users = this.users.map((u) => ({
            ...u,
            is_active: u.id === userId ? 1 : 0
        }));
    }

    async searchUsers(query: string): Promise<UserAccount[]> {
        if (!query.trim()) {
            return this.users;
        }
        return await invoke<UserAccount[]>("search_users", { query });
    }
}

export const accountsStore = new AccountsStore();