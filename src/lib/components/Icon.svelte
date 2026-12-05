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
        | "close"
        | "cart"
        | "utensils"
        | "car"
        | "pill"
        | "receipt"
        | "repeat"
        | "coins"
        | "electronics"
        | "laptop"
        | "computer"
        | "phone";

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
    {:else if name === "cart"}
        <circle cx="9" cy="20" r="1.5" />
        <circle cx="18" cy="20" r="1.5" />
        <path d="M2.5 3.5h3l2.2 11a1.5 1.5 0 0 0 1.5 1.2h8.6a1.5 1.5 0 0 0 1.4-1.1L21 7.5H6.5" />
    {:else if name === "utensils"}
        <path d="M5 3v7a3 3 0 0 0 6 0V3M8 3v18" />
        <path d="M16 3v18M16 3c2.2 0 3.5 1.8 3.5 4.5S18.2 12 16 12" />
    {:else if name === "car"}
        <path d="M5 16l1.5-5.5A2 2 0 0 1 8.4 9h7.2a2 2 0 0 1 1.9 1.5L19 16" />
        <rect x="3.5" y="13.5" width="17" height="5" rx="1.5" />
        <circle cx="7.5" cy="18.5" r="1.5" />
        <circle cx="16.5" cy="18.5" r="1.5" />
    {:else if name === "pill"}
        <path d="m10.5 20.5 10-10a4.95 4.95 0 1 0-7-7l-10 10a4.95 4.95 0 1 0 7 7Z" />
        <path d="m8.5 8.5 7 7" />
    {:else if name === "receipt"}
        <path d="M5 3v18l2-1.5 2.5 1.5 2.5-1.5 2.5 1.5 2.5-1.5 2 1.5V3l-2 1.5L14.5 3 12 4.5 9.5 3 7 4.5 5 3Z" />
        <path d="M8.5 9h7M8.5 13h7M8.5 17h4" />
    {:else if name === "repeat"}
        <path d="m17 2 4 4-4 4" />
        <path d="M3 11V9a4 4 0 0 1 4-4h14" />
        <path d="m7 22-4-4 4-4" />
        <path d="M21 13v2a4 4 0 0 1-4 4H3" />
    {:else if name === "coins"}
        <circle cx="9" cy="9" r="5" />
        <path d="M14.1 10.4A5 5 0 1 1 10.4 14.1" />
        <path d="M9 7v4M7.8 8.5h2.4" />
    {:else if name === "electronics"}
        <rect x="6" y="6" width="12" height="12" rx="2" />
        <rect x="9.5" y="9.5" width="5" height="5" rx="0.5" />
        <path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4" />
    {:else if name === "laptop"}
        <rect x="4" y="5" width="16" height="11" rx="1.5" />
        <path d="M2 19h20" />
    {:else if name === "computer"}
        <rect x="3" y="4" width="18" height="12" rx="2" />
        <path d="M8 20h8M12 16v4" />
    {:else if name === "phone"}
        <rect x="7" y="2.5" width="10" height="19" rx="2" />
        <path d="M11 18h2" />
    {/if}
</svg>