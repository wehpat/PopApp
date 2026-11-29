<script lang="ts">
    export type IconName =
        | "home"
        | "wallet"
        | "target"
        | "calendar"
        | "note"
        | "grid"
        | "search"
        | "bell"
        | "plus"
        | "arrow"
        | "trend"
        | "check"
        | "more"
        | "sparkle"
        | "close";

    let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg
        aria-hidden="true"
        width={size}
        height={size}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
        stroke-linecap="round"
        stroke-linejoin="round"
>
    {#if name === "home"}
        <path d="m3 10 9-7 9 7" />
        <path d="M5 9v11h14V9" />
        <path d="M9 20v-6h6v6" />
    {:else if name === "wallet"}
        <path d="M4 6.5h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-12a2 2 0 0 1 2-2h11" />
        <path d="M16 12h4" />
        <circle cx="16" cy="12" r=".5" fill="currentColor" />
    {:else if name === "target"}
        <circle cx="12" cy="12" r="8.5" />
        <circle cx="12" cy="12" r="4.5" />
        <circle cx="12" cy="12" r=".8" fill="currentColor" />
    {:else if name === "calendar"}
        <rect x="3" y="5" width="18" height="16" rx="2" />
        <path d="M16 3v4M8 3v4M3 10h18" />
    {:else if name === "note"}
        <path d="M5 3h14v18H5z" />
        <path d="M9 8h6M9 12h6M9 16h4" />
    {:else if name === "grid"}
        <rect x="3" y="3" width="7" height="7" rx="1" />
        <rect x="14" y="3" width="7" height="7" rx="1" />
        <rect x="3" y="14" width="7" height="7" rx="1" />
        <rect x="14" y="14" width="7" height="7" rx="1" />
    {:else if name === "search"}
        <circle cx="11" cy="11" r="7" />
        <path d="m20 20-4-4" />
    {:else if name === "bell"}
        <path d="M18 9a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9" />
        <path d="M10 21h4" />
    {:else if name === "plus"}
        <path d="M12 5v14M5 12h14" />
    {:else if name === "arrow"}
        <path d="M5 12h14" />
        <path d="m14 7 5 5-5 5" />
    {:else if name === "trend"}
        <path d="m3 17 6-6 4 4 8-9" />
        <path d="M15 6h6v6" />
    {:else if name === "check"}
        <path d="m5 12 4 4L19 6" />
    {:else if name === "more"}
        <circle cx="5" cy="12" r="1" fill="currentColor" />
        <circle cx="12" cy="12" r="1" fill="currentColor" />
        <circle cx="19" cy="12" r="1" fill="currentColor" />
    {:else if name === "sparkle"}
        <path d="m12 3 1.4 4.1L17 9l-3.6 1.9L12 15l-1.4-4.1L7 9l3.6-1.9L12 3Z" />
        <path d="m19 15 .7 2.2L22 18.5l-2.3 1.3L19 22l-.7-2.2-2.3-1.3 2.3-1.3L19 15Z" />
    {:else if name === "close"}
        <path d="m6 6 12 12M18 6 6 18" />
    {/if}
</svg>