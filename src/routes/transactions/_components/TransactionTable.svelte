<script lang="ts">
    import StoreLogo from '$lib/components/StoreLogo.svelte';
    import {
        formatPlainAmount,
        formatSignedAmount,
        getUserMeta,
        type Transaction
    } from '$lib/types/transaction';

    type Props = {
        transactions: Transaction[];
        totalCount: number;
        deleting?: boolean;
        onselect: (tx: Transaction) => void;
        ondelete?: (ids: string[]) => Promise<void> | void;
    };

    let {
        transactions,
        totalCount,
        deleting = false,
        onselect,
        ondelete
    }: Props = $props();

    let selectedIds = $state<string[]>([]);
    let confirmingDelete = $state(false);
    let selectAllCheckbox = $state<HTMLInputElement | null>(null);

    $effect(() => {
        const visibleIds = new Set(transactions.map((tx) => tx.id));
        const pruned = selectedIds.filter((id) => visibleIds.has(id));
        if (pruned.length !== selectedIds.length) {
            selectedIds = pruned;
        }
        if (pruned.length === 0 && confirmingDelete) {
            confirmingDelete = false;
        }
    });

    let selectedSet = $derived(new Set(selectedIds));
    let allSelected = $derived(
        transactions.length > 0 && transactions.every((tx) => selectedSet.has(tx.id))
    );
    let someSelected = $derived(selectedIds.length > 0 && !allSelected);

    $effect(() => {
        if (selectAllCheckbox) {
            selectAllCheckbox.indeterminate = someSelected;
        }
    });
    let selectedEvidenceCount = $derived(
        transactions.filter(
            (tx) => selectedSet.has(tx.id) && Boolean(tx.evidenceFilePath || tx.evidenceName)
        ).length
    );

    function toggleAll() {
        if (deleting) return;
        confirmingDelete = false;
        if (allSelected) {
            selectedIds = [];
        } else {
            selectedIds = transactions.map((tx) => tx.id);
        }
    }

    function toggleRow(id: string) {
        if (deleting) return;
        confirmingDelete = false;
        if (selectedSet.has(id)) {
            selectedIds = selectedIds.filter((item) => item !== id);
        } else {
            selectedIds = [...selectedIds, id];
        }
    }

    function clearSelection() {
        if (deleting) return;
        selectedIds = [];
        confirmingDelete = false;
    }

    async function confirmDeleteSelected() {
        if (deleting || selectedIds.length === 0 || !ondelete) return;
        const idsToDelete = [...selectedIds];
        try {
            await ondelete(idsToDelete);
            selectedIds = [];
            confirmingDelete = false;
        } catch {
            confirmingDelete = false;
        }
    }
</script>

{#snippet trashIcon()}
    <svg
            width="14"
            height="14"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
    >
        <path d="M3 6h18" />
        <path d="M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2" />
        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
        <path d="M10 11v6" />
        <path d="M14 11v6" />
    </svg>
{/snippet}

{#snippet eyeIcon()}
    <svg
            width="14"
            height="14"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
    >
        <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7-10-7-10-7Z" />
        <circle cx="12" cy="12" r="3" />
    </svg>
{/snippet}

{#if selectedIds.length > 0 && ondelete}
    <div class="tx-bulk-bar" role="region" aria-label="Selected transactions actions">
        <div class="tx-bulk-info">
            <span class="tx-bulk-count">
                {selectedIds.length} {selectedIds.length === 1 ? 'transaction' : 'transactions'} selected
            </span>
            {#if selectedEvidenceCount > 0}
                <span class="tx-bulk-meta">
                    · {selectedEvidenceCount} {selectedEvidenceCount === 1 ? 'evidence file' : 'evidence files'} will also be deleted
                </span>
            {/if}
        </div>
        <div class="tx-bulk-actions">
            {#if confirmingDelete}
                <span class="tx-bulk-confirm-text">Permanently delete?</span>
                <button
                        type="button"
                        class="tx-bulk-btn"
                        disabled={deleting}
                        onclick={() => (confirmingDelete = false)}
                >
                    Cancel
                </button>
                <button
                        type="button"
                        class="tx-bulk-btn danger solid"
                        disabled={deleting}
                        onclick={confirmDeleteSelected}
                >
                    {@render trashIcon()}
                    <span>{deleting ? 'Deleting...' : 'Confirm delete'}</span>
                </button>
            {:else}
                <button
                        type="button"
                        class="tx-bulk-btn"
                        disabled={deleting}
                        onclick={clearSelection}
                >
                    Clear
                </button>
                <button
                        type="button"
                        class="tx-bulk-btn danger"
                        disabled={deleting}
                        onclick={() => (confirmingDelete = true)}
                >
                    {@render trashIcon()}
                    <span>Delete selected</span>
                </button>
            {/if}
        </div>
    </div>
{/if}

<div class="tx-table-wrap">
    <table class="tx-table">
        <thead>
        <tr>
            <th class="col-check">
                <input
                        bind:this={selectAllCheckbox}
                        type="checkbox"
                        aria-label="Select all"
                        class="tx-checkbox"
                        checked={allSelected}
                        disabled={transactions.length === 0 || deleting}
                        onchange={toggleAll}
                />
            </th>
            <th>Transaction</th>
            <th>User</th>
            <th>Type</th>
            <th>Store / Remarks</th>
            <th class="text-right">Amount</th>
            <th>Status</th>
            <th class="col-action text-right">Details</th>
        </tr>
        </thead>
        <tbody>
        {#each transactions as tx (tx.id)}
            <tr
                    class="tx-row"
                    class:selected={selectedSet.has(tx.id)}
                    onclick={() => onselect(tx)}
            >
                <td class="col-check" onclick={(e) => e.stopPropagation()}>
                    <input
                            type="checkbox"
                            aria-label={`Select ${tx.id}`}
                            class="tx-checkbox"
                            checked={selectedSet.has(tx.id)}
                            disabled={deleting}
                            onchange={() => toggleRow(tx.id)}
                    />
                </td>
                <td>
                    <p class="tx-primary-text">{tx.id}</p>
                    <p class="tx-secondary-text">{tx.date} · {tx.time}</p>
                </td>
                <td>
                    <div class="tx-person">
                        {#if tx.splitWith?.length}
                            <div class="tx-avatar-stack">
                                <div
                                        class="tx-avatar"
                                        style="background-color: {tx.avatarBg}; color: {tx.avatarColor};"
                                >
                                    {tx.initials}
                                </div>
                                {#each tx.splitWith.slice(0, 2) as memberName (memberName)}
                                    {@const member = getUserMeta(memberName)}
                                    <div
                                            class="tx-avatar stacked"
                                            style="background-color: {member.avatarBg}; color: {member.avatarColor};"
                                            title={member.name}
                                    >
                                        {member.initials}
                                    </div>
                                {/each}
                            </div>
                            <div>
                                <p class="tx-primary-text">{tx.user} + {tx.splitWith.join(', ')}</p>
                                <p class="tx-secondary-text">
                                    {tx.roleLabel} · {tx.splitWith.length + 1} people
                                </p>
                            </div>
                        {:else}
                            <div
                                    class="tx-avatar"
                                    style="background-color: {tx.avatarBg}; color: {tx.avatarColor};"
                            >
                                {tx.initials}
                            </div>
                            <div>
                                <p class="tx-primary-text">{tx.user}</p>
                                <p class="tx-secondary-text">{tx.roleLabel}</p>
                            </div>
                        {/if}
                    </div>
                </td>
                <td>
                    <span class="tx-type">{tx.type}</span>
                </td>
                <td>
                    <div class="tx-store-cell">
                        <StoreLogo storeId={tx.storeId} size={28} />
                        <div>
                            <p class="tx-primary-text">{tx.storeName ?? 'Store'}</p>
                            {#if tx.remarks}
                                <p class="tx-secondary-text">{tx.remarks}</p>
                            {:else if tx.items?.length}
                                <p class="tx-secondary-text">
                                    {tx.items.length} {tx.items.length === 1 ? 'item' : 'items'}
                                </p>
                            {:else if tx.evidenceName}
                                <p class="tx-secondary-text">1 attachment</p>
                            {:else}
                                <p class="tx-secondary-text">{tx.type}</p>
                            {/if}
                        </div>
                    </div>
                </td>
                <td class="text-right">
						<span class="tx-amount" class:positive={tx.sign > 0}>
							{formatSignedAmount(tx.amount, tx.sign, tx.currency)}
						</span>
                    {#if tx.personShares?.length}
                        {@const allEqual = tx.personShares.every(
                            (s) => s.amount === tx.personShares?.[0]?.amount
                        )}
                        <p class="tx-owed-subtext">
                            {#if allEqual && tx.personShares.length > 1}
                                {formatPlainAmount(tx.personShares[0].amount, tx.currency)} each
                            {:else}
                                {tx.personShares
                                    .map((s) => `${s.user}: ${formatPlainAmount(s.amount, tx.currency)}`)
                                    .join(' · ')}
                            {/if}
                        </p>
                    {/if}
                </td>
                <td>
						<span
                                class="tx-badge"
                                class:settled={tx.status === 'Settled'}
                                class:partial={tx.status === 'Partial'}
                                class:unpaid={tx.status === 'Unpaid'}
                        >
							<span class="tx-badge-dot"></span>
                            {tx.status}
						</span>
                </td>
                <td class="col-action text-right" onclick={(e) => e.stopPropagation()}>
                    <button type="button" class="tx-view-btn" onclick={() => onselect(tx)}>
                        {@render eyeIcon()}
                        <span>View</span>
                    </button>
                </td>
            </tr>
        {/each}
        </tbody>
    </table>

    {#if transactions.length === 0}
        <div class="tx-empty">No transactions match your search.</div>
    {/if}
</div>

<div class="tx-footer">
    <p class="tx-count">
        Showing <strong>{transactions.length}</strong> of <strong>{totalCount}</strong> transactions
    </p>
    <div class="tx-pagination">
        <button type="button" class="tx-page-btn muted">Previous</button>
        <button type="button" class="tx-page-num active">1</button>
        <button type="button" class="tx-page-btn">Next</button>
    </div>
</div>

<style>
    .tx-bulk-bar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        flex-wrap: wrap;
        padding: 12px 20px;
        border-bottom: 1px solid #f0d8d6;
        background: #fdf5f4;
    }

    .tx-bulk-info {
        display: flex;
        align-items: center;
        gap: 6px;
        flex-wrap: wrap;
        font-size: 12px;
    }

    .tx-bulk-count {
        font-weight: 700;
        color: #1f2d27;
    }

    .tx-bulk-meta {
        font-weight: 500;
        color: #8c3f39;
    }

    .tx-bulk-actions {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .tx-bulk-confirm-text {
        font-size: 12px;
        font-weight: 600;
        color: #9f352e;
        margin-right: 4px;
    }

    .tx-bulk-btn {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        border: 1px solid #d7deda;
        border-radius: 7px;
        background: #ffffff;
        padding: 6px 12px;
        font-size: 11px;
        font-weight: 600;
        color: #34423b;
        cursor: pointer;
        transition: 0.14s ease;
    }

    .tx-bulk-btn:hover:not(:disabled) {
        border-color: #aeb8b3;
        background: #f5f7f6;
    }

    .tx-bulk-btn.danger {
        border-color: #e6b8b5;
        background: #ffffff;
        color: #b94a42;
    }

    .tx-bulk-btn.danger:hover:not(:disabled) {
        border-color: #b94a42;
        background: #fcebea;
    }

    .tx-bulk-btn.danger.solid {
        border-color: #b94a42;
        background: #b94a42;
        color: #ffffff;
    }

    .tx-bulk-btn.danger.solid:hover:not(:disabled) {
        border-color: #993730;
        background: #993730;
    }

    .tx-bulk-btn:disabled {
        opacity: 0.55;
        cursor: not-allowed;
    }

    .tx-table-wrap {
        overflow-x: auto;
    }

    .tx-table {
        width: 100%;
        min-width: 960px;
        border-collapse: collapse;
        text-align: left;
    }

    .tx-table thead tr {
        border-bottom: 1px solid #e7ebe9;
        background: #fafbfa;
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.09em;
        color: #8a938e;
    }

    .tx-table th {
        padding: 14px 12px;
    }

    .tx-table th.col-check,
    .tx-table td.col-check {
        width: 40px;
        padding-left: 20px;
    }

    .tx-table th.col-action,
    .tx-table td.col-action {
        width: 96px;
        padding-right: 20px;
    }

    .tx-row {
        border-bottom: 1px solid #edf0ee;
        transition: background 0.15s ease;
        cursor: pointer;
    }

    .tx-row:last-child {
        border-bottom: 0;
    }

    .tx-row:hover {
        background: #f7faf8;
    }

    .tx-row.selected {
        background: #f2f7f4;
    }

    .tx-row.selected:hover {
        background: #eaf2ed;
    }

    .tx-row td {
        padding: 16px 12px;
    }

    .tx-checkbox {
        accent-color: #173126;
    }

    .tx-primary-text {
        font-size: 12px;
        font-weight: 600;
        color: #26342e;
    }

    .tx-secondary-text {
        margin-top: 4px;
        font-size: 11px;
        color: #909893;
    }

    .tx-person,
    .tx-store-cell {
        display: flex;
        align-items: center;
        gap: 12px;
    }

    .tx-avatar-stack {
        display: flex;
        align-items: center;
    }

    .tx-avatar {
        width: 32px;
        height: 32px;
        border-radius: 9999px;
        flex-shrink: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 10px;
        font-weight: 700;
    }

    .tx-avatar.stacked {
        margin-left: -10px;
        border: 2px solid #ffffff;
    }

    .tx-type {
        font-size: 12px;
        font-weight: 500;
        color: #58635e;
    }

    .text-right {
        text-align: right;
    }

    .tx-amount {
        font-size: 12px;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        color: #25332d;
    }

    .tx-amount.positive {
        color: #3f8447;
    }

    .tx-owed-subtext {
        margin-top: 4px;
        font-size: 11px;
        font-weight: 600;
        font-variant-numeric: tabular-nums;
        color: #3f8447;
    }

    .tx-badge {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        border-radius: 9999px;
        padding: 4px 10px;
        font-size: 10px;
        font-weight: 700;
    }

    .tx-badge.settled {
        background: #eef8e9;
        color: #438044;
    }

    .tx-badge.partial {
        background: #fff6dc;
        color: #a16e13;
    }

    .tx-badge.unpaid {
        background: #fcebea;
        color: #b94a42;
    }

    .tx-badge-dot {
        width: 6px;
        height: 6px;
        border-radius: 9999px;
        background: currentColor;
    }

    .tx-view-btn {
        display: inline-flex;
        align-items: center;
        gap: 5px;
        border: 1px solid #dce2df;
        border-radius: 7px;
        background: #ffffff;
        padding: 5px 10px;
        font-size: 11px;
        font-weight: 600;
        color: #34423b;
        transition: 0.14s ease;
    }

    .tx-view-btn:hover {
        border-color: #203f3b;
        background: #203f3b;
        color: #ffffff;
    }

    .tx-empty {
        padding: 64px 0;
        text-align: center;
        font-size: 14px;
        color: #818a85;
    }

    .tx-footer {
        display: flex;
        align-items: center;
        justify-content: space-between;
        border-top: 1px solid #e7ebe9;
        padding: 16px 20px;
    }

    .tx-count {
        font-size: 12px;
        color: #828b86;
    }

    .tx-count strong {
        font-weight: 600;
        color: #34423b;
    }

    .tx-pagination {
        display: flex;
        align-items: center;
        gap: 4px;
    }

    .tx-page-btn {
        border-radius: 6px;
        border: 1px solid #dce2df;
        background: #ffffff;
        padding: 6px 12px;
        font-size: 11px;
        font-weight: 600;
        color: #46524c;
    }

    .tx-page-btn.muted {
        color: #929a96;
    }

    .tx-page-num {
        width: 28px;
        height: 28px;
        border: 0;
        border-radius: 6px;
        background: transparent;
        font-size: 11px;
        font-weight: 600;
        color: #66716b;
    }

    .tx-page-num:hover {
        background: #eef1ef;
    }

    .tx-page-num.active {
        background: #173126;
        color: #ffffff;
    }
</style>