<script lang="ts">
    import { onMount } from 'svelte';
    import AddTransactionModal from './_components/AddTransactionModal.svelte';
    import TransactionDashboardSummary from './_components/TransactionDashboardSummary.svelte';
    import TransactionDetailsModal from './_components/TransactionDetailsModal.svelte';
    import TransactionTable from './_components/TransactionTable.svelte';
    import UserBalancesSummary from './_components/UserBalancesSummary.svelte';
    import type { GenerateBalanceReportPayload } from './_components/GenerateBalanceReportModal.svelte';
    import { accountsStore } from '$lib/stores/accounts.svelte';
    import {
        transactionsStore,
        type CreateTransactionResponse
    } from '$lib/stores/transactions.svelte';
    import {
        TX_TYPE_OPTIONS,
        type CurrencyCode,
        type Transaction
    } from '$lib/types/transaction';

    let transactions = $derived(transactionsStore.transactions);
    let activeUser = $derived(accountsStore.activeUser);
    let dashboardSummary = $derived(transactionsStore.dashboardSummary);
    let query = $state('');
    let selectedType = $state('All types');
    let selectedTxId = $state<string | null>(null);
    let selectedTx = $derived<Transaction | null>(
        selectedTxId ? (transactions.find((tx) => tx.id === selectedTxId) ?? null) : null
    );
    let fifoNotice = $state<{ tone: 'success' | 'info' | 'error'; message: string } | null>(null);

    onMount(async () => {
        await accountsStore.init();
    });

    $effect(() => {
        const activeUserId = accountsStore.activeUser?.id;
        if (accountsStore.initialized && activeUserId) {
            void transactionsStore.init(false, activeUserId);
        } else if (accountsStore.initialized && !activeUserId) {
            transactionsStore.transactions = [];
            transactionsStore.loadedUserId = null;
            transactionsStore.dashboardSummary = null;
        }
    });

    function handleCurrencyChange(currency: CurrencyCode) {
        const activeUserId = accountsStore.activeUser?.id;
        if (!activeUserId) return;
        void transactionsStore.loadDashboardSummary(activeUserId, currency);
    }

    function handleSelectUserSummary(userName: string) {
        if (query.trim().toLowerCase() === userName.trim().toLowerCase()) {
            query = '';
        } else {
            query = userName;
        }
    }

    function handleGenerateBalanceReport(payload: GenerateBalanceReportPayload) {
        const names = payload.users.map((u) => u.userName).join(', ');
        fifoNotice = {
            tone: 'info',
            message: `Prepared ${payload.format} balance report for ${payload.users.length} ${payload.users.length === 1 ? 'user' : 'users'} (${names}) in ${payload.currency}. Backend ${payload.format} generation is ready to be connected.`
        };
    }

    let filtered = $derived(
        transactions.filter((tx) => {
            const splitNames = tx.splitWith?.join(' ') ?? '';
            const matchesQuery = `${tx.user} ${splitNames} ${tx.id} ${tx.storeName ?? ''} ${tx.remarks}`
                .toLowerCase()
                .includes(query.toLowerCase());
            return matchesQuery && (selectedType === 'All types' || tx.type === selectedType);
        })
    );

    function handleTransactionCreated(res: CreateTransactionResponse) {
        if (res.fifo_summary.allocations_created > 0) {
            fifoNotice = {
                tone: 'success',
                message: `Saved ${res.transaction.id} · FIFO applied ${res.fifo_summary.allocations_created} allocation(s) across ${res.fifo_summary.affected_transaction_ids.length} transaction(s).`
            };
        } else {
            fifoNotice = {
                tone: 'info',
                message: `Saved ${res.transaction.id} to local SQLite.`
            };
        }
    }

    async function handleRunFifoSettlement() {
        fifoNotice = null;
        try {
            const summary = await transactionsStore.runFifoSettlement();
            if (summary.allocations_created > 0) {
                fifoNotice = {
                    tone: 'success',
                    message: `FIFO reconciled ${summary.allocations_created} allocation(s) across ${summary.affected_transaction_ids.length} transaction(s).`
                };
            } else {
                fifoNotice = {
                    tone: 'info',
                    message: 'FIFO check complete — no unspent payments matched open balances.'
                };
            }
        } catch (err) {
            fifoNotice = {
                tone: 'error',
                message: err instanceof Error ? err.message : String(err)
            };
        }
    }

    function openDetails(tx: Transaction) {
        selectedTxId = tx.id;
    }

    function closeDetails() {
        selectedTxId = null;
    }

    async function handleDeleteTransactions(ids: string[]) {
        fifoNotice = null;
        try {
            const res = await transactionsStore.deleteTransactions(ids);
            if (selectedTxId && res.deleted_ids.includes(selectedTxId)) {
                selectedTxId = null;
            }
            const txLabel = res.deleted_count === 1 ? 'transaction' : 'transactions';
            const evidenceSuffix =
                res.evidence_files_deleted > 0
                    ? ` and ${res.evidence_files_deleted} evidence ${res.evidence_files_deleted === 1 ? 'file' : 'files'}`
                    : '';
            fifoNotice = {
                tone: 'success',
                message: `Deleted ${res.deleted_count} ${txLabel}${evidenceSuffix}.`
            };
        } catch (err) {
            fifoNotice = {
                tone: 'error',
                message: err instanceof Error ? err.message : String(err)
            };
            throw err;
        }
    }
</script>

{#snippet icon(name: 'search' | 'filter' | 'close', size = 18)}
    <svg
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
    >
        {#if name === 'search'}
            <circle cx="11" cy="11" r="7" />
            <path d="m20 20-4-4" />
        {:else if name === 'filter'}
            <path d="M4 6h16M7 12h10M10 18h4" />
        {:else if name === 'close'}
            <path d="M18 6 6 18M6 6l12 12" />
        {/if}
    </svg>
{/snippet}

<div class="tx-page">
    <div class="tx-header">
        <div>
            <p class="tx-eyebrow">Financial activity</p>
            <h1 class="tx-title">Transactions</h1>
            <p class="tx-subtitle">Track expenses, shared splits, and item-level balances across users.</p>
        </div>
        <div class="tx-header-actions">
            <div class="tx-sync">
                <span class="tx-sync-dot"></span>
                <span>{transactionsStore.loading ? 'Loading SQLite...' : 'Local SQLite synced'}</span>
            </div>
            <button
                    type="button"
                    class="tx-fifo-btn"
                    disabled={transactionsStore.reconciling || transactionsStore.loading}
                    onclick={handleRunFifoSettlement}
            >
                {transactionsStore.reconciling ? 'Reconciling FIFO...' : 'Run FIFO Settle'}
            </button>
            <AddTransactionModal oncreate={handleTransactionCreated} />
        </div>
    </div>

    {#if fifoNotice}
        <div
                class="tx-notice"
                class:success={fifoNotice.tone === 'success'}
                class:error={fifoNotice.tone === 'error'}
                role="status"
        >
            <span>{fifoNotice.message}</span>
            <button
                    type="button"
                    class="tx-notice-close"
                    aria-label="Dismiss notice"
                    onclick={() => (fifoNotice = null)}
            >
                {@render icon('close', 14)}
            </button>
        </div>
    {/if}

    {#if transactionsStore.error}
        <div class="tx-notice error" role="alert">
            <span>{transactionsStore.error}</span>
        </div>
    {/if}

    <TransactionDashboardSummary
        summary={dashboardSummary}
        {activeUser}
        loading={transactionsStore.dashboardLoading}
        oncurrencychange={handleCurrencyChange}
    />

    <UserBalancesSummary
        users={dashboardSummary?.userSummaries ?? []}
        currency={dashboardSummary?.currency ?? 'PHP'}
        activeUserName={activeUser ? activeUser.display_name.trim() || activeUser.username : 'Current User'}
        loading={transactionsStore.dashboardLoading}
        limit={5}
        activeFilterName={query}
        onselectuser={handleSelectUserSummary}
        ongenerate={handleGenerateBalanceReport}
    />

    <section class="tx-card">
        <div class="tx-toolbar">
            <div class="tx-search-wrap">
                <span class="tx-search-icon">{@render icon('search', 17)}</span>
                <input
                        bind:value={query}
                        placeholder="Search user, ID, store, or remarks..."
                        class="tx-search-input"
                />
            </div>

            <div class="tx-filters">
                <div class="tx-select-wrap">
                    <select bind:value={selectedType} class="tx-select">
                        <option>All types</option>
                        {#each TX_TYPE_OPTIONS as option (option.id)}
                            <option value={option.id}>{option.label}</option>
                        {/each}
                    </select>
                    <span class="tx-select-icon">{@render icon('filter', 15)}</span>
                </div>
            </div>
        </div>

        <TransactionTable
                transactions={filtered}
                totalCount={transactions.length}
                deleting={transactionsStore.deleting}
                onselect={openDetails}
                ondelete={handleDeleteTransactions}
        />
    </section>
</div>

<TransactionDetailsModal transaction={selectedTx} onclose={closeDetails} />

<style>
    .tx-page {
        max-width: 1440px;
        margin: 0 auto;
        padding: 36px;
        color: #17211d;
    }

    .tx-header {
        margin-bottom: 28px;
        display: flex;
        align-items: flex-end;
        justify-content: space-between;
        gap: 16px;
    }

    .tx-eyebrow {
        margin-bottom: 6px;
        font-size: 12px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.12em;
        color: #77916a;
    }

    .tx-title {
        font-size: 32px;
        font-weight: 700;
        letter-spacing: -0.04em;
        color: #17251f;
    }

    .tx-subtitle {
        margin-top: 4px;
        font-size: 14px;
        color: #77807b;
    }

    .tx-header-actions {
        display: flex;
        align-items: center;
        gap: 16px;
    }

    .tx-sync {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 12px;
        color: #758079;
    }

    .tx-sync-dot {
        width: 8px;
        height: 8px;
        border-radius: 9999px;
        background: #69ae62;
    }

    .tx-fifo-btn {
        height: 38px;
        padding: 0 14px;
        border-radius: 8px;
        border: 1px solid #cfd9d4;
        background: #ffffff;
        color: #203f3b;
        font-size: 12px;
        font-weight: 600;
        cursor: pointer;
        transition: background 0.15s ease, border-color 0.15s ease;
    }

    .tx-fifo-btn:hover:not(:disabled) {
        background: #f3f8f5;
        border-color: #203f3b;
    }

    .tx-fifo-btn:disabled {
        opacity: 0.6;
        cursor: wait;
    }

    .tx-notice {
        margin-bottom: 16px;
        padding: 11px 14px;
        border-radius: 10px;
        border: 1px solid #d9e4de;
        background: #f6faf7;
        color: #244038;
        font-size: 12px;
        font-weight: 600;
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
    }

    .tx-notice.success {
        border-color: #cbe5c4;
        background: #eef8e9;
        color: #2e6632;
    }

    .tx-notice.error {
        border-color: #f0cbc7;
        background: #fcebea;
        color: #9e352e;
    }

    .tx-notice-close {
        border: 0;
        background: transparent;
        color: inherit;
        cursor: pointer;
        display: grid;
        place-items: center;
        padding: 2px;
    }

    .tx-card {
        overflow: hidden;
        border-radius: 16px;
        border: 1px solid #dfe4e1;
        background: #ffffff;
        box-shadow: 0 1px 2px rgba(16, 37, 29, 0.03);
    }

    .tx-toolbar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        border-bottom: 1px solid #e5e9e7;
        padding: 16px;
    }

    .tx-search-wrap {
        position: relative;
        max-width: 448px;
        flex: 1;
    }

    .tx-search-icon {
        position: absolute;
        left: 12px;
        top: 50%;
        transform: translateY(-50%);
        color: #8b948f;
        display: flex;
    }

    .tx-search-input {
        height: 40px;
        width: 100%;
        border-radius: 8px;
        border: 1px solid #dce2df;
        background: #fafbfa;
        padding: 0 16px 0 40px;
        font-size: 14px;
        outline: none;
        transition: border-color 0.15s, box-shadow 0.15s;
    }

    .tx-search-input::placeholder {
        color: #a0a7a3;
    }

    .tx-search-input:focus {
        border-color: #769e68;
        box-shadow: 0 0 0 3px rgba(201, 243, 106, 0.3);
    }

    .tx-filters {
        display: flex;
        gap: 8px;
    }

    .tx-select-wrap {
        position: relative;
    }

    .tx-select {
        height: 40px;
        appearance: none;
        border-radius: 8px;
        border: 1px solid #dce2df;
        background: #ffffff;
        padding: 0 32px 0 36px;
        font-size: 12px;
        font-weight: 600;
        color: #46524c;
        outline: none;
        cursor: pointer;
    }

    .tx-select-icon {
        pointer-events: none;
        position: absolute;
        left: 12px;
        top: 50%;
        transform: translateY(-50%);
        color: #748079;
        display: flex;
    }

    @media (max-width: 767px) {
        .tx-page {
            padding: 20px;
        }
        .tx-header,
        .tx-toolbar {
            flex-direction: column;
            align-items: stretch;
        }
        .tx-title {
            font-size: 28px;
        }
    }
</style>