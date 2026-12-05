<script lang="ts">
    import type { UserBalanceSummary } from '$lib/stores/transactions.svelte';
    import GenerateBalanceReportModal, {
        type GenerateBalanceReportPayload
    } from './GenerateBalanceReportModal.svelte';
    import {
        formatPlainAmount,
        formatSignedAmount,
        getUserMeta,
        type CurrencyCode
    } from '$lib/types/transaction';

    type Props = {
        users: UserBalanceSummary[];
        currency: CurrencyCode;
        activeUserName?: string;
        loading?: boolean;
        limit?: number;
        activeFilterName?: string;
        onselectuser?: (userName: string) => void;
        ongenerate?: (payload: GenerateBalanceReportPayload) => void;
    };

    let {
        users,
        currency,
        activeUserName = 'Current User',
        loading = false,
        limit = 5,
        activeFilterName = '',
        onselectuser,
        ongenerate
    }: Props = $props();

    let showAll = $state(false);
    let minimized = $state(false);
    let generateModalOpen = $state(false);

    let visibleUsers = $derived(users.slice(0, limit));
    let hiddenUsers = $derived(users.slice(limit));
    let hasMore = $derived(hiddenUsers.length > 0);
    let usersWithBalanceCount = $derived(
        users.filter((u) => u.owesYou > 0 || u.youOwe > 0 || u.netBalance !== 0).length
    );

    $effect(() => {
        if (hiddenUsers.length === 0 && showAll) {
            showAll = false;
        }
    });

    function toggleShowAll() {
        showAll = !showAll;
    }

    function toggleMinimized() {
        minimized = !minimized;
    }

    function handleUserClick(userName: string) {
        onselectuser?.(userName);
    }
</script>

{#snippet hamburgerIcon()}
    <svg
        width="16"
        height="16"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
    >
        <path d="M4 7h16" />
        <path d="M4 12h16" />
        <path d="M4 17h16" />
    </svg>
{/snippet}

{#snippet closeIcon()}
    <svg
        width="15"
        height="15"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
    >
        <path d="M18 6 6 18M6 6l12 12" />
    </svg>
{/snippet}

{#snippet generateIcon()}
    <svg
        width="14"
        height="14"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
    >
        <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
        <path d="M14 2v6h6" />
        <path d="M12 18v-6" />
        <path d="m9 15 3 3 3-3" />
    </svg>
{/snippet}

{#snippet minimizeIcon()}
    <svg
        width="14"
        height="14"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2.2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
    >
        <path d="M5 12h14" />
    </svg>
{/snippet}

{#snippet restoreIcon()}
    <svg
        width="14"
        height="14"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
    >
        <path d="M12 5v14M5 12h14" />
    </svg>
{/snippet}

{#snippet userCard(user: UserBalanceSummary)}
    {@const meta = getUserMeta(user.userName)}
    {@const isFiltered =
        activeFilterName.trim().length > 0 &&
        activeFilterName.trim().toLowerCase() === user.userName.trim().toLowerCase()}
    <button
        type="button"
        class="user-card"
        class:filtered={isFiltered}
        onclick={() => handleUserClick(user.userName)}
        title="Click to filter transactions by {user.userName}"
    >
        <span class="user-card-top">
            <span class="user-identity">
                <span
                    class="user-avatar"
                    style:background={meta.avatarBg}
                    style:color={meta.avatarColor}
                >
                    {meta.initials}
                </span>
                <span class="user-name-wrap">
                    <span class="user-name">{user.userName}</span>
                    {#if user.unpaidCount > 0}
                        <span class="user-open-count">
                            {user.unpaidCount} open {user.unpaidCount === 1 ? 'item' : 'items'}
                        </span>
                    {:else}
                        <span class="user-open-count">Settled</span>
                    {/if}
                </span>
            </span>

            <span
                class="net-pill"
                class:positive={user.netBalance > 0}
                class:negative={user.netBalance < 0}
            >
                {#if user.netBalance > 0}
                    {formatSignedAmount(user.netBalance, 1, currency)}
                {:else if user.netBalance < 0}
                    {formatSignedAmount(user.netBalance, -1, currency)}
                {:else}
                    Settled
                {/if}
            </span>
        </span>

        <span class="user-card-metrics">
            <span class="metric-box">
                <span class="metric-label">Owes you</span>
                <span class="metric-value" class:positive={user.owesYou > 0}>
                    {formatPlainAmount(user.owesYou, currency)}
                </span>
            </span>
            <span class="metric-divider"></span>
            <span class="metric-box">
                <span class="metric-label">You owe</span>
                <span class="metric-value" class:negative={user.youOwe > 0}>
                    {formatPlainAmount(user.youOwe, currency)}
                </span>
            </span>
        </span>
    </button>
{/snippet}

<section class="users-panel" class:minimized aria-label="Per-user balance summary">
    <div class="users-header">
        <div>
            <h3 class="users-title">User Balances</h3>
            <p class="users-subtitle">
                How much each user owes you and how much you owe them.
            </p>
        </div>

        <div class="users-header-right">
            <span class="users-count">
                {#if users.length === 0}
                    0 users
                {:else if hasMore && !showAll && !minimized}
                    Showing {visibleUsers.length} of {users.length}
                {:else}
                    {users.length} {users.length === 1 ? 'user' : 'users'}
                {/if}
            </span>

            <button
                type="button"
                class="generate-btn"
                title={usersWithBalanceCount === 0
                    ? 'No users with an active balance to generate'
                    : 'Generate balance report (PDF or XLSX)'}
                onclick={() => (generateModalOpen = true)}
            >
                <span class="generate-icon">
                    {@render generateIcon()}
                </span>
                <span>Generate</span>
            </button>

            {#if hasMore && !minimized}
                <button
                    type="button"
                    class="hamburger-btn"
                    class:expanded={showAll}
                    aria-expanded={showAll}
                    aria-controls="hidden-user-balances"
                    aria-label={showAll
                        ? 'Hide additional users'
                        : `Show ${hiddenUsers.length} more users`}
                    onclick={toggleShowAll}
                >
                    <span class="hamburger-icon">
                        {#if showAll}
                            {@render closeIcon()}
                        {:else}
                            {@render hamburgerIcon()}
                        {/if}
                    </span>
                    <span>
                        {showAll ? 'Show less' : `+${hiddenUsers.length} more`}
                    </span>
                </button>
            {/if}

            <button
                type="button"
                class="minimize-btn"
                class:minimized
                aria-expanded={!minimized}
                aria-controls="user-balances-content"
                aria-label={minimized ? 'Restore user balances' : 'Minimize user balances'}
                title={minimized ? 'Restore user balances' : 'Minimize user balances'}
                onclick={toggleMinimized}
            >
                <span class="minimize-icon">
                    {#if minimized}
                        {@render restoreIcon()}
                    {:else}
                        {@render minimizeIcon()}
                    {/if}
                </span>
                <span>{minimized ? 'Expand' : 'Minimize'}</span>
            </button>
        </div>
    </div>

    {#if !minimized}
        <div id="user-balances-content">
            {#if loading && users.length === 0}
                <div class="users-empty">Loading user balances...</div>
            {:else if users.length === 0}
                <div class="users-empty">
                    No other users found yet. Add users in Manage Accounts or record a shared transaction to see balances here.
                </div>
            {:else}
                <div class="users-grid">
                    {#each visibleUsers as user (user.userId)}
                        {@render userCard(user)}
                    {/each}
                </div>

                {#if hasMore && showAll}
                    <div id="hidden-user-balances" class="users-more-drawer">
                        <div class="users-more-label">
                            <span>Other users ({hiddenUsers.length})</span>
                        </div>
                        <div class="users-grid">
                            {#each hiddenUsers as user (user.userId)}
                                {@render userCard(user)}
                            {/each}
                        </div>
                    </div>
                {/if}
            {/if}
        </div>
    {/if}
</section>

<GenerateBalanceReportModal
    open={generateModalOpen}
    {users}
    {currency}
    {activeUserName}
    onclose={() => (generateModalOpen = false)}
    {ongenerate}
/>

<style>
    .users-panel {
        margin-bottom: 20px;
        border-radius: 16px;
        border: 1px solid #dfe4e1;
        background: #ffffff;
        padding: 16px 20px;
        box-shadow: 0 1px 2px rgba(16, 37, 29, 0.03);
    }

    .users-panel.minimized {
        padding: 12px 20px;
    }

    .users-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        margin-bottom: 14px;
        flex-wrap: wrap;
    }

    .users-panel.minimized .users-header {
        margin-bottom: 0;
    }

    .users-title {
        font-size: 15px;
        font-weight: 700;
        color: #17251f;
        letter-spacing: -0.02em;
    }

    .users-subtitle {
        margin-top: 2px;
        font-size: 12px;
        color: #77837c;
    }

    .users-header-right {
        display: flex;
        align-items: center;
        gap: 10px;
        margin-left: auto;
        flex-shrink: 0;
    }

    .users-count {
        font-size: 12px;
        font-weight: 600;
        color: #6b7871;
        white-space: nowrap;
    }

    .generate-btn {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        height: 34px;
        padding: 0 12px;
        border-radius: 9px;
        border: 1px solid #203f3b;
        background: #203f3b;
        color: #ffffff;
        font-size: 12px;
        font-weight: 600;
        white-space: nowrap;
        flex-shrink: 0;
        cursor: pointer;
        transition: background 0.15s ease, border-color 0.15s ease;
    }

    .generate-btn:hover {
        background: #18312e;
        border-color: #18312e;
    }

    .generate-icon {
        display: inline-flex;
        align-items: center;
    }

    .hamburger-btn {
        display: inline-flex;
        align-items: center;
        gap: 7px;
        height: 34px;
        padding: 0 12px;
        border-radius: 9px;
        border: 1px solid #cfd9d4;
        background: #ffffff;
        color: #203f3b;
        font-size: 12px;
        font-weight: 600;
        cursor: pointer;
        transition: background 0.15s ease, border-color 0.15s ease, color 0.15s ease;
    }

    .hamburger-btn:hover {
        background: #f3f8f5;
        border-color: #203f3b;
    }

    .hamburger-btn.expanded {
        background: #203f3b;
        border-color: #203f3b;
        color: #ffffff;
    }

    .hamburger-icon {
        display: inline-flex;
        align-items: center;
    }

    .minimize-btn {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        height: 34px;
        padding: 0 12px;
        border-radius: 9px;
        border: 1px solid #cfd9d4;
        background: #ffffff;
        color: #203f3b;
        font-size: 12px;
        font-weight: 600;
        white-space: nowrap;
        flex-shrink: 0;
        cursor: pointer;
        transition: background 0.15s ease, border-color 0.15s ease, color 0.15s ease;
    }

    .minimize-btn:hover {
        background: #f3f8f5;
        border-color: #203f3b;
    }

    .minimize-btn.minimized {
        background: #203f3b;
        border-color: #203f3b;
        color: #ffffff;
    }

    .minimize-btn.minimized:hover {
        background: #2a514c;
        border-color: #2a514c;
    }

    .minimize-icon {
        display: inline-flex;
        align-items: center;
    }

    .users-empty {
        padding: 20px 12px;
        text-align: center;
        font-size: 13px;
        color: #7b8680;
        border-radius: 10px;
        background: #fafbfa;
        border: 1px dashed #dce2df;
    }

    .users-grid {
        display: grid;
        grid-template-columns: repeat(5, minmax(0, 1fr));
        gap: 10px;
    }

    .user-card {
        text-align: left;
        border-radius: 12px;
        border: 1px solid #e5eae7;
        background: #fafbfa;
        padding: 12px;
        display: flex;
        flex-direction: column;
        gap: 10px;
        cursor: pointer;
        transition: border-color 0.15s ease, background 0.15s ease, box-shadow 0.15s ease;
    }

    .user-card:hover {
        border-color: #9cb995;
        background: #ffffff;
        box-shadow: 0 2px 8px rgba(23, 37, 31, 0.05);
    }

    .user-card.filtered {
        border-color: #203f3b;
        background: #f3f8f5;
        box-shadow: 0 0 0 2px rgba(32, 63, 59, 0.12);
    }

    .user-card-top {
        display: flex;
        align-items: flex-start;
        justify-content: space-between;
        gap: 8px;
    }

    .user-identity {
        display: flex;
        align-items: center;
        gap: 8px;
        min-width: 0;
    }

    .user-avatar {
        width: 30px;
        height: 30px;
        border-radius: 9px;
        display: grid;
        place-items: center;
        font-size: 11px;
        font-weight: 700;
        flex-shrink: 0;
    }

    .user-name-wrap {
        display: flex;
        flex-direction: column;
        min-width: 0;
    }

    .user-name {
        font-size: 13px;
        font-weight: 700;
        color: #17251f;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .user-open-count {
        font-size: 10.5px;
        color: #7c8882;
    }

    .net-pill {
        font-size: 10.5px;
        font-weight: 700;
        padding: 2px 7px;
        border-radius: 9999px;
        background: #ebefed;
        color: #5b6862;
        white-space: nowrap;
        flex-shrink: 0;
        font-variant-numeric: tabular-nums;
    }

    .net-pill.positive {
        background: #e4f4df;
        color: #246129;
    }

    .net-pill.negative {
        background: #fce8e6;
        color: #a6342c;
    }

    .user-card-metrics {
        display: flex;
        align-items: center;
        gap: 8px;
        padding-top: 8px;
        border-top: 1px solid #e9eeeb;
    }

    .metric-box {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .metric-divider {
        width: 1px;
        height: 24px;
        background: #e5eae7;
        flex-shrink: 0;
    }

    .metric-label {
        font-size: 10px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.05em;
        color: #7d8983;
    }

    .metric-value {
        font-size: 12.5px;
        font-weight: 700;
        color: #4b5852;
        font-variant-numeric: tabular-nums;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .metric-value.positive {
        color: #21662a;
    }

    .metric-value.negative {
        color: #b4342b;
    }

    .users-more-drawer {
        margin-top: 12px;
        padding-top: 12px;
        border-top: 1px dashed #d8e0dc;
    }

    .users-more-label {
        margin-bottom: 10px;
        font-size: 11px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.08em;
        color: #6b7871;
    }

    @media (max-width: 1200px) {
        .users-grid {
            grid-template-columns: repeat(3, minmax(0, 1fr));
        }
    }

    @media (max-width: 820px) {
        .users-grid {
            grid-template-columns: repeat(2, minmax(0, 1fr));
        }
    }

    @media (max-width: 520px) {
        .users-grid {
            grid-template-columns: 1fr;
        }
    }
</style>
