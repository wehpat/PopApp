<script lang="ts">
    import { getAvatarColor, getInitials, type UserAccount } from '$lib/stores/accounts.svelte';
    import type { TransactionDashboardSummary } from '$lib/stores/transactions.svelte';
    import {
        formatPlainAmount,
        formatSignedAmount,
        type CurrencyCode
    } from '$lib/types/transaction';

    type Props = {
        summary: TransactionDashboardSummary | null;
        activeUser: UserAccount | null;
        loading?: boolean;
        oncurrencychange?: (currency: CurrencyCode) => void;
    };

    let {
        summary,
        activeUser,
        loading = false,
        oncurrencychange
    }: Props = $props();

    let currency = $derived<CurrencyCode>(summary?.currency ?? 'PHP');
    let availableCurrencies = $derived<CurrencyCode[]>(summary?.availableCurrencies ?? ['PHP']);
    let minimized = $state(false);

    function toggleMinimized() {
        minimized = !minimized;
    }

    let activeDisplayName = $derived(
        activeUser ? activeUser.display_name.trim() || activeUser.username : 'No active user'
    );
    let activeInitials = $derived(activeUser ? getInitials(activeDisplayName) : '?');
    let activeAvatarBg = $derived(
        activeUser ? getAvatarColor(activeUser.username || activeDisplayName) : '#dfe4e1'
    );

    let totalOwedToYou = $derived(summary?.totalOwedToYou ?? 0);
    let totalYouOwe = $derived(summary?.totalYouOwe ?? 0);
    let netDebtPosition = $derived(summary?.netDebtPosition ?? 0);
    let totalIncome = $derived(summary?.totalIncome ?? 0);
    let totalExpenses = $derived(summary?.totalExpenses ?? 0);
    let totalInvestment = $derived(summary?.totalInvestment ?? 0);
    let debtorsCount = $derived(summary?.debtorsCount ?? 0);
    let creditorsCount = $derived(summary?.creditorsCount ?? 0);

    let netTone = $derived<'positive' | 'negative' | 'neutral'>(
        netDebtPosition > 0 ? 'positive' : netDebtPosition < 0 ? 'negative' : 'neutral'
    );
</script>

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

<section class="dash-wrap" class:minimized aria-label="Financial summary dashboard">
    <div class="dash-top">
        <div class="dash-user">
            <span class="dash-avatar" style:background={activeAvatarBg}>
                {activeInitials}
            </span>
            <div>
                <p class="dash-eyebrow">Active Account Summary</p>
                <div class="dash-user-line">
                    <h2 class="dash-user-name">{activeDisplayName}</h2>
                    {#if activeUser?.username}
                        <span class="dash-username">@{activeUser.username}</span>
                    {/if}
                </div>
            </div>
        </div>

        <div class="dash-controls">
            {#if loading}
                <span class="dash-loading">Updating...</span>
            {/if}
            {#if availableCurrencies.length > 1}
                <div class="dash-currency-group" role="group" aria-label="Summary currency">
                    {#each availableCurrencies as code (code)}
                        <button
                            type="button"
                            class="dash-currency-btn"
                            class:active={code === currency}
                            onclick={() => oncurrencychange?.(code)}
                        >
                            {code}
                        </button>
                    {/each}
                </div>
            {:else}
                <span class="dash-currency-pill">{currency}</span>
            {/if}
            <button
                type="button"
                class="dash-minimize-btn"
                class:minimized
                aria-expanded={!minimized}
                aria-controls="dashboard-summary-grid"
                aria-label={minimized ? 'Restore active account summary' : 'Minimize active account summary'}
                title={minimized ? 'Restore summary' : 'Minimize summary'}
                onclick={toggleMinimized}
            >
                <span class="dash-minimize-icon">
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
        <div id="dashboard-summary-grid" class="dash-grid">
        <article class="kpi-card kpi-primary">
            <div class="kpi-head">
                <span class="kpi-label">Owed to You</span>
                <span class="kpi-badge positive">Receivable</span>
            </div>
            <p class="kpi-value positive">{formatPlainAmount(totalOwedToYou, currency)}</p>
            <p class="kpi-sub">
                {#if debtorsCount > 0}
                    Total owed by {debtorsCount} {debtorsCount === 1 ? 'user' : 'users'}
                {:else}
                    All users settled with you
                {/if}
            </p>
        </article>

        <article class="kpi-card">
            <div class="kpi-head">
                <span class="kpi-label">You Owe</span>
                <span class="kpi-badge negative">Debt</span>
            </div>
            <p class="kpi-value" class:negative={totalYouOwe > 0}>
                {formatPlainAmount(totalYouOwe, currency)}
            </p>
            <p class="kpi-sub">
                {#if creditorsCount > 0}
                    Open balance to {creditorsCount} {creditorsCount === 1 ? 'user' : 'users'}
                {:else}
                    No open debts
                {/if}
            </p>
        </article>

        <article class="kpi-card">
            <div class="kpi-head">
                <span class="kpi-label">Net Debt Position</span>
                <span
                    class="kpi-badge"
                    class:positive={netTone === 'positive'}
                    class:negative={netTone === 'negative'}
                >
                    {netTone === 'positive' ? 'In your favor' : netTone === 'negative' ? 'You owe net' : 'Even'}
                </span>
            </div>
            <p
                class="kpi-value"
                class:positive={netTone === 'positive'}
                class:negative={netTone === 'negative'}
            >
                {netDebtPosition === 0
                    ? formatPlainAmount(0, currency)
                    : formatSignedAmount(netDebtPosition, netDebtPosition > 0 ? 1 : -1, currency)}
            </p>
            <p class="kpi-sub">Owed to you minus what you owe</p>
        </article>

        <article class="kpi-card">
            <div class="kpi-head">
                <span class="kpi-label">Income</span>
                <span class="kpi-badge positive">Inflow</span>
            </div>
            <p class="kpi-value">{formatPlainAmount(totalIncome, currency)}</p>
            <p class="kpi-sub">Recorded income for {activeDisplayName}</p>
        </article>

        <article class="kpi-card">
            <div class="kpi-head">
                <span class="kpi-label">Expenses</span>
                <span class="kpi-badge">Personal</span>
            </div>
            <p class="kpi-value">{formatPlainAmount(totalExpenses, currency)}</p>
            <p class="kpi-sub">Your share of paid expenses</p>
        </article>

        <article class="kpi-card">
            <div class="kpi-head">
                <span class="kpi-label">Investment</span>
                <span class="kpi-badge accent">Assets</span>
            </div>
            <p class="kpi-value">{formatPlainAmount(totalInvestment, currency)}</p>
            <p class="kpi-sub">Total recorded investments</p>
        </article>
        </div>
    {/if}
</section>

<style>
    .dash-wrap {
        margin-bottom: 16px;
        border-radius: 16px;
        border: 1px solid #dfe4e1;
        background: #ffffff;
        padding: 16px 20px;
        box-shadow: 0 1px 2px rgba(16, 37, 29, 0.03);
    }

    .dash-wrap.minimized {
        padding: 12px 20px;
    }

    .dash-top {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        margin-bottom: 16px;
        flex-wrap: wrap;
    }

    .dash-wrap.minimized .dash-top {
        margin-bottom: 0;
    }

    .dash-user {
        display: flex;
        align-items: center;
        gap: 12px;
    }

    .dash-avatar {
        width: 38px;
        height: 38px;
        border-radius: 11px;
        display: grid;
        place-items: center;
        font-size: 13px;
        font-weight: 700;
        color: #1f2d27;
        flex-shrink: 0;
    }

    .dash-eyebrow {
        font-size: 11px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.1em;
        color: #77916a;
    }

    .dash-user-line {
        display: flex;
        align-items: baseline;
        gap: 8px;
        margin-top: 2px;
    }

    .dash-user-name {
        font-size: 16px;
        font-weight: 700;
        color: #17251f;
        letter-spacing: -0.02em;
    }

    .dash-username {
        font-size: 12px;
        color: #7b8680;
    }

    .dash-controls {
        display: flex;
        align-items: center;
        gap: 10px;
        margin-left: auto;
        flex-shrink: 0;
    }

    .dash-loading {
        font-size: 12px;
        color: #758079;
    }

    .dash-currency-pill {
        padding: 4px 10px;
        border-radius: 9999px;
        border: 1px solid #dce2df;
        background: #fafbfa;
        font-size: 11px;
        font-weight: 700;
        color: #46524c;
        letter-spacing: 0.04em;
    }

    .dash-currency-group {
        display: inline-flex;
        padding: 2px;
        border-radius: 9px;
        border: 1px solid #dce2df;
        background: #f6f8f7;
        gap: 2px;
    }

    .dash-currency-btn {
        border: 0;
        background: transparent;
        color: #5c6862;
        font-size: 11px;
        font-weight: 700;
        padding: 4px 10px;
        border-radius: 7px;
        cursor: pointer;
        transition: background 0.15s ease, color 0.15s ease;
    }

    .dash-currency-btn.active {
        background: #203f3b;
        color: #ffffff;
    }

    .dash-minimize-btn {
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

    .dash-minimize-btn:hover {
        background: #f3f8f5;
        border-color: #203f3b;
    }

    .dash-minimize-btn.minimized {
        background: #203f3b;
        border-color: #203f3b;
        color: #ffffff;
    }

    .dash-minimize-btn.minimized:hover {
        background: #2a514c;
        border-color: #2a514c;
    }

    .dash-minimize-icon {
        display: inline-flex;
        align-items: center;
    }

    .dash-grid {
        display: grid;
        grid-template-columns: repeat(3, minmax(0, 1fr));
        gap: 12px;
    }

    .kpi-card {
        border-radius: 12px;
        border: 1px solid #e6ebe8;
        background: #fafbfa;
        padding: 14px 16px;
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .kpi-card.kpi-primary {
        border-color: #cbe5c4;
        background: linear-gradient(135deg, #f3faf0 0%, #fafdf9 100%);
    }

    .kpi-head {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
    }

    .kpi-label {
        font-size: 12px;
        font-weight: 600;
        color: #57645e;
    }

    .kpi-badge {
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.06em;
        padding: 2px 7px;
        border-radius: 9999px;
        background: #ebefed;
        color: #56635d;
    }

    .kpi-badge.positive {
        background: #e4f4df;
        color: #26612b;
    }

    .kpi-badge.negative {
        background: #fce8e6;
        color: #a6342c;
    }

    .kpi-badge.accent {
        background: #e3eef4;
        color: #26536b;
    }

    .kpi-value {
        font-size: 22px;
        font-weight: 700;
        letter-spacing: -0.03em;
        color: #17251f;
        font-variant-numeric: tabular-nums;
    }

    .kpi-value.positive {
        color: #21662a;
    }

    .kpi-value.negative {
        color: #b4342b;
    }

    .kpi-sub {
        font-size: 11.5px;
        color: #77837c;
    }

    @media (max-width: 960px) {
        .dash-grid {
            grid-template-columns: repeat(2, minmax(0, 1fr));
        }
    }

    @media (max-width: 600px) {
        .dash-grid {
            grid-template-columns: 1fr;
        }
    }
</style>
