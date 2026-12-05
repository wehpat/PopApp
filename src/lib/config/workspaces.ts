import type { IconName } from "$lib/components/Icon.svelte";

export interface NavItem {
    label: string;
    href: string;
    icon: IconName;
    badgeCount?: number;
}

export interface WorkspaceConfig {
    id: string;
    title: string;
    moduleLabel: string;
    icon: IconName;
    defaultRoute: string;
    nav: NavItem[];
}

export const WORKSPACES: Record<string, WorkspaceConfig> = {
    finance: {
        id: "finance",
        title: "Finance Workspace",
        moduleLabel: "Finance",
        icon: "wallet",
        defaultRoute: "/",
        nav: [
            { label: "Dashboard", href: "/", icon: "home" },
            { label: "Transactions", href: "/transactions", icon: "wallet", badgeCount: 1  },
            { label: "Plan Monitoring", href: "/plan-monitoring", icon: "target"},
            { label: "Planner", href: "/planner", icon: "calendar" },
            { label: "Notes", href: "/notes", icon: "note" },
        ],
    },
    health: {
        id: "health",
        title: "Health Workspace",
        moduleLabel: "Health",
        icon: "target",
        defaultRoute: "/health",
        nav: [
            { label: "Dashboard", href: "/health", icon: "home" },
            { label: "Health Monitoring", href: "/health/monitoring", icon: "target" },
            { label: "Health History", href: "/health/history", icon: "calendar" },
            { label: "Health Notes", href: "/health/notes", icon: "note" },
        ],
    },
};