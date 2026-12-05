<script lang="ts">
    import StoreLogo from '$lib/components/StoreLogo.svelte';
    import { accountsStore } from '$lib/stores/accounts.svelte';
    import { transactionsStore } from '$lib/stores/transactions.svelte';
    import {
        formatPlainAmount,
        formatSignedAmount,
        getUserMeta,
        type Transaction
    } from '$lib/types/transaction';

    type Props = {
        transaction: Transaction | null;
        onclose: () => void;
    };

    let { transaction, onclose }: Props = $props();

    let openingEvidence = $state(false);
    let evidenceError = $state<string | null>(null);

    $effect(() => {
        // Reset evidence view state when switching transactions or closing
        transaction?.id;
        openingEvidence = false;
        evidenceError = null;
    });

    function getEvidenceFilename(tx: Transaction): string | undefined {
        if (tx.evidenceName) return tx.evidenceName;
        if (!tx.evidenceFilePath) return undefined;
        const parts = tx.evidenceFilePath.split(/[\\/]/);
        return parts[parts.length - 1] || tx.evidenceFilePath;
    }

    let evidenceFilename = $derived(transaction ? getEvidenceFilename(transaction) : undefined);

    async function handleOpenEvidence() {
        if (!transaction || openingEvidence) return;
        openingEvidence = true;
        evidenceError = null;
        try {
            await transactionsStore.openEvidence(transaction.id);
        } catch (err) {
            evidenceError = err instanceof Error ? err.message : String(err);
        } finally {
            openingEvidence = false;
        }
    }

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === 'Escape' && transaction) {
            onclose();
        }
    }
</script>

<svelte:window onkeydown={handleKeydown} />

{#snippet icon(name: 'close' | 'receipt' | 'paperclip' | 'external', size = 18)}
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
        {#if name === 'close'}
            <path d="M18 6 6 18M6 6l12 12" />
        {:else if name === 'receipt'}
            <path d="M4 2v20l2-1 2 1 2-1 2 1 2-1 2 1 2-1 2 1V2l-2 1-2-1-2 1-2-1-2 1-2-1-2 1-2-1Z" />
            <path d="M8 7h8M8 11h8M8 15h5" />
        {:else if name === 'paperclip'}
            <path d="m21.44 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48" />
        {:else if name === 'external'}
            <path d="M15 3h6v6" />
            <path d="M10 14 21 3" />
            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
        {/if}
    </svg>
{/snippet}

{#if transaction}
    <div
        class="tx-modal-backdrop"
        role="presentation"
        onclick={(e) => {
            if (e.target === e.currentTarget) onclose();
        }}
    >
        <div class="tx-modal" role="dialog" aria-modal="true" aria-labelledby="tx-modal-title">
            <div class="tx-modal-top">
                <div class="tx-modal-id-group">
                    <div class="tx-modal-icon">
                        {@render icon('receipt', 18)}
                    </div>
                    <div>
                        <p class="tx-modal-kicker">{transaction.id}</p>
                        <h2 id="tx-modal-title" class="tx-modal-title">Transaction Details</h2>
                    </div>
                </div>
                <button
                    type="button"
                    class="tx-modal-close"
                    aria-label="Close transaction details"
                    onclick={onclose}
                >
                    {@render icon('close', 16)}
                </button>
            </div>

            <div class="tx-modal-hero">
                <div>
                    <span class="tx-modal-label">Total Amount</span>
                    <p class="tx-modal-amount" class:positive={transaction.sign > 0}>
                        {formatSignedAmount(transaction.amount, transaction.sign, transaction.currency)}
                    </p>
                    {#if transaction.originalAmount && transaction.partialPayments?.length}
                        {@const totalPartial = transaction.partialPayments.reduce((s, p) => s + p.amount, 0)}
                        <p class="tx-modal-hero-sub">
                            Original {formatPlainAmount(transaction.originalAmount, transaction.currency)} − Partial {formatPlainAmount(totalPartial, transaction.currency)}
                        </p>
                    {/if}
                    {#if transaction.personShares?.length}
                        {@const totalOwed = transaction.personShares.reduce((s, p) => s + p.amount, 0)}
                        <p class="tx-modal-hero-sub">
                            {formatPlainAmount(totalOwed, transaction.currency)} remaining owed to you
                        </p>
                    {/if}
                    {#if transaction.type === 'Payment'}
                        {@const allocated = transaction.paidAmount ?? 0}
                        {@const remainingCredit = Math.max(0, Number((transaction.amount - allocated).toFixed(2)))}
                        <p class="tx-modal-hero-sub">
                            Allocated {formatPlainAmount(allocated, transaction.currency)}
                            {#if remainingCredit > 0}
                                · Carry-forward credit {formatPlainAmount(remainingCredit, transaction.currency)}
                            {/if}
                        </p>
                    {:else if (transaction.roleLabel === 'Owes you' || transaction.roleLabel === 'You owe') && (transaction.paidAmount ?? 0) > 0}
                        {@const paid = transaction.paidAmount ?? 0}
                        {@const remaining = Math.max(0, Number((transaction.amount - paid).toFixed(2)))}
                        <p class="tx-modal-hero-sub">
                            Paid {formatPlainAmount(paid, transaction.currency)} · Remaining {formatPlainAmount(remaining, transaction.currency)}
                        </p>
                    {/if}
                </div>
                <span
                    class="tx-badge"
                    class:settled={transaction.status === 'Settled'}
                    class:partial={transaction.status === 'Partial'}
                    class:unpaid={transaction.status === 'Unpaid'}
                >
                    <span class="tx-badge-dot"></span>
                    {transaction.status}
                </span>
            </div>

            {#if transaction.splits?.length}
                <div class="tx-modal-section">
                    <span class="tx-modal-label">
                        Split Breakdown ({transaction.splits.length + 1} People)
                    </span>
                    <div class="tx-items-box">
                        {#each transaction.splits as split (split.id)}
                            {@const personMeta = getUserMeta(split.userName)}
                            {@const remainingSplit = Math.max(0, Number((split.owedAmount - split.paidAmount).toFixed(2)))}
                            <div class="tx-item-row">
                                <div class="tx-modal-user">
                                    <div
                                        class="tx-avatar small"
                                        style="background-color: {personMeta.avatarBg}; color: {personMeta.avatarColor};"
                                    >
                                        {personMeta.initials}
                                    </div>
                                    <div>
                                        <p class="tx-item-name">{split.userName}</p>
                                        <p class="tx-item-qty">
                                            {#if split.isPaid}
                                                Settled ({formatPlainAmount(split.owedAmount, transaction.currency)})
                                            {:else if split.paidAmount > 0}
                                                Paid {formatPlainAmount(split.paidAmount, transaction.currency)} of {formatPlainAmount(split.owedAmount, transaction.currency)}
                                            {:else}
                                                Owes you
                                            {/if}
                                        </p>
                                    </div>
                                </div>
                                <span class="tx-item-price positive">
                                    {split.isPaid
                                        ? 'Settled'
                                        : `+${formatPlainAmount(remainingSplit, transaction.currency)}`}
                                </span>
                            </div>
                        {/each}
                        <div class="tx-item-row">
                            <div class="tx-modal-user">
                                <div
                                    class="tx-avatar small"
                                    style="background-color: {transaction.avatarBg}; color: {transaction.avatarColor};"
                                >
                                    {transaction.initials}
                                </div>
                                <div>
                                    <p class="tx-item-name">{transaction.user} (Payor)</p>
                                    <p class="tx-item-qty">Your share</p>
                                </div>
                            </div>
                            <span class="tx-item-price">
                                {formatPlainAmount(transaction.payorShare ?? 0, transaction.currency)}
                            </span>
                        </div>
                    </div>
                </div>
            {:else if transaction.personShares?.length}
                <div class="tx-modal-section">
                    <span class="tx-modal-label">
                        Split Breakdown ({transaction.personShares.length + 1} People)
                    </span>
                    <div class="tx-items-box">
                        {#each transaction.personShares as share (share.user)}
                            {@const personMeta = getUserMeta(share.user)}
                            <div class="tx-item-row">
                                <div class="tx-modal-user">
                                    <div
                                        class="tx-avatar small"
                                        style="background-color: {personMeta.avatarBg}; color: {personMeta.avatarColor};"
                                    >
                                        {personMeta.initials}
                                    </div>
                                    <div>
                                        <p class="tx-item-name">{personMeta.name}</p>
                                        <p class="tx-item-qty">Owes you</p>
                                    </div>
                                </div>
                                <span class="tx-item-price positive">
                                    +{formatPlainAmount(share.amount, transaction.currency)}
                                </span>
                            </div>
                        {/each}
                        <div class="tx-item-row">
                            <div class="tx-modal-user">
                                <div
                                    class="tx-avatar small"
                                    style="background-color: {transaction.avatarBg}; color: {transaction.avatarColor};"
                                >
                                    {transaction.initials}
                                </div>
                                <div>
                                    <p class="tx-item-name">{transaction.user} (Payor)</p>
                                    <p class="tx-item-qty">Your share</p>
                                </div>
                            </div>
                            <span class="tx-item-price">
                                {formatPlainAmount(transaction.payorShare ?? 0, transaction.currency)}
                            </span>
                        </div>
                    </div>
                </div>
            {:else if transaction.debt_summary && Object.keys(transaction.debt_summary).length > 0}
                <div class="tx-modal-section">
                    <span class="tx-modal-label">Debt Summary</span>
                    <div class="tx-items-box">
                        {#each Object.entries(transaction.debt_summary) as [debtorId, entry] (debtorId)}
                            {@const isActiveDebtor = debtorId === 'You' || debtorId === accountsStore.activeUser?.id}
                            {@const personMeta = getUserMeta(debtorId)}
                            <div class="tx-item-row">
                                <div class="tx-modal-user">
                                    <div
                                        class="tx-avatar small"
                                        style="background-color: {personMeta.avatarBg}; color: {personMeta.avatarColor};"
                                    >
                                        {personMeta.initials}
                                    </div>
                                    <div>
                                        <p class="tx-item-name">{entry.name}</p>
                                        <p class="tx-item-qty">
                                            {isActiveDebtor ? 'You owe' : 'Owes'}
                                        </p>
                                    </div>
                                </div>
                                <span class="tx-item-price" class:positive={!isActiveDebtor}>
                                    {formatPlainAmount(entry.amount, transaction.currency)}
                                </span>
                            </div>
                        {/each}
                    </div>
                </div>
            {/if}

            {#if transaction.partialPayments?.length}
                <div class="tx-modal-section">
                    <span class="tx-modal-label">
                        Partial Payments ({transaction.partialPayments.length})
                    </span>
                    <div class="tx-items-box">
                        {#each transaction.partialPayments as pp (pp.id)}
                            {@const personMeta = getUserMeta(pp.user)}
                            <div class="tx-item-row">
                                <div class="tx-modal-user">
                                    <div
                                        class="tx-avatar small"
                                        style="background-color: {personMeta.avatarBg}; color: {personMeta.avatarColor};"
                                    >
                                        {personMeta.initials}
                                    </div>
                                    <div>
                                        <p class="tx-item-name">{personMeta.name} · {pp.method}</p>
                                        {#if pp.method === 'Offset' && pp.note}
                                            <p class="tx-item-qty">{pp.note}</p>
                                        {/if}
                                    </div>
                                </div>
                                <span class="tx-item-price positive">
                                    −{formatPlainAmount(pp.amount, transaction.currency)}
                                </span>
                            </div>
                        {/each}
                    </div>
                </div>
            {/if}

            <div class="tx-modal-grid">
                <div class="tx-modal-field">
                    <span class="tx-modal-label">User</span>
                    <div class="tx-modal-user">
                        <div
                            class="tx-avatar"
                            style="background-color: {transaction.avatarBg}; color: {transaction.avatarColor};"
                        >
                            {transaction.initials}
                        </div>
                        <div>
                            <p class="tx-primary-text">{transaction.user}</p>
                            <p class="tx-secondary-text">{transaction.roleLabel}</p>
                        </div>
                    </div>
                </div>

                <div class="tx-modal-field">
                    <span class="tx-modal-label">Type</span>
                    <p class="tx-primary-text">{transaction.type}</p>
                    <p class="tx-secondary-text">{transaction.currency}</p>
                </div>

                <div class="tx-modal-field">
                    <span class="tx-modal-label">Date & Time</span>
                    <p class="tx-primary-text">{transaction.date}</p>
                    <p class="tx-secondary-text">{transaction.time}</p>
                </div>

                <div class="tx-modal-field">
                    <span class="tx-modal-label">Direction</span>
                    <p class="tx-primary-text">
                        {transaction.sign > 0 ? 'Incoming / Owed to you' : 'Outgoing / Paid'}
                    </p>
                    <p class="tx-secondary-text">Sign: {transaction.sign > 0 ? '+1' : '-1'}</p>
                </div>
            </div>

            <div class="tx-modal-section">
                <span class="tx-modal-label">Store / Remarks</span>
                <div class="tx-modal-store">
                    <StoreLogo storeId={transaction.storeId} size={32} />
                    <div>
                        <p class="tx-modal-remarks">{transaction.storeName ?? 'Store'}</p>
                        {#if transaction.remarks}
                            <p class="tx-modal-store-desc">{transaction.remarks}</p>
                        {/if}
                    </div>
                </div>
                {#if transaction.notes}
                    <p class="tx-modal-notes">{transaction.notes}</p>
                {/if}
            </div>

            {#if evidenceFilename}
                <div class="tx-modal-section">
                    <span class="tx-modal-label">Evidence / Proof</span>
                    <button
                        type="button"
                        class="tx-evidence-btn"
                        disabled={openingEvidence}
                        onclick={handleOpenEvidence}
                        title="Open attached evidence file"
                    >
                        <span class="tx-evidence-left">
                            {@render icon('paperclip', 14)}
                            <span class="tx-evidence-name">{evidenceFilename}</span>
                        </span>
                        <span class="tx-evidence-action">
                            <span>{openingEvidence ? 'Opening...' : 'View'}</span>
                            {@render icon('external', 13)}
                        </span>
                    </button>
                    {#if evidenceError}
                        <p class="tx-evidence-error" role="alert">{evidenceError}</p>
                    {/if}
                </div>
            {/if}

            {#if transaction.items?.length}
                <div class="tx-modal-section">
                    <span class="tx-modal-label">Items Breakdown</span>
                    <div class="tx-items-box">
                        {#each transaction.items as item (item.id)}
                            <div class="tx-item-row">
                                <div>
                                    <div class="tx-item-title-line">
                                        <p class="tx-item-name">{item.name}</p>
                                        {#if transaction.splitWith?.length}
                                            <span class="tx-item-tag" class:limited={item.assignedUsers.length > 0}>
                                                {item.assignedUsers.length === 0
                                                    ? `Split ÷ ${transaction.splitWith.length + 1}`
                                                    : `${item.assignedUsers.join(', ')} only`}
                                            </span>
                                        {/if}
                                    </div>
                                    <p class="tx-item-qty">Qty: {item.qty}</p>
                                </div>
                                <span class="tx-item-price">
                                    {formatPlainAmount(item.price, transaction.currency)}
                                </span>
                            </div>
                        {/each}
                    </div>
                </div>
            {/if}

            <div class="tx-modal-actions">
                <button type="button" class="tx-modal-done" onclick={onclose}>Close</button>
            </div>
        </div>
    </div>
{/if}

<style>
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

    .tx-avatar.small {
        width: 28px;
        height: 28px;
        font-size: 10px;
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

    .tx-modal-backdrop {
        position: fixed;
        inset: 0;
        z-index: 60;
        background: rgba(12, 27, 25, 0.48);
        backdrop-filter: blur(3px);
        display: grid;
        place-items: center;
        padding: 20px;
        animation: txFade 0.15s ease;
    }

    .tx-modal {
        width: 100%;
        max-width: 580px;
        max-height: 90vh;
        overflow-y: auto;
        background: #ffffff;
        border: 1px solid #e1e6e4;
        border-radius: 16px;
        padding: 26px;
        box-shadow: 0 24px 80px rgba(16, 32, 29, 0.25);
        animation: txRise 0.18s ease;
    }

    .tx-modal-top {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        margin-bottom: 20px;
    }

    .tx-modal-id-group {
        display: flex;
        align-items: center;
        gap: 12px;
    }

    .tx-modal-icon {
        width: 40px;
        height: 40px;
        border-radius: 10px;
        background: #e6f1ec;
        color: #203f3b;
        display: grid;
        place-items: center;
    }

    .tx-modal-kicker {
        font-size: 11px;
        font-weight: 700;
        letter-spacing: 0.08em;
        text-transform: uppercase;
        color: #77916a;
    }

    .tx-modal-title {
        font-size: 19px;
        font-weight: 700;
        color: #17251f;
        letter-spacing: -0.02em;
    }

    .tx-modal-close {
        width: 32px;
        height: 32px;
        border: 0;
        border-radius: 50%;
        background: #f2f4f4;
        color: #647076;
        display: grid;
        place-items: center;
        cursor: pointer;
    }

    .tx-modal-close:hover {
        background: #e5e9e8;
        color: #17251f;
    }

    .tx-modal-label {
        display: block;
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.08em;
        color: #8a938e;
        margin-bottom: 6px;
    }

    .tx-modal-hero {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 16px 18px;
        border-radius: 12px;
        background: #f8faf9;
        border: 1px solid #e6ece9;
        margin-bottom: 20px;
    }

    .tx-modal-amount {
        font-size: 24px;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        color: #17251f;
    }

    .tx-modal-amount.positive {
        color: #3f8447;
    }

    .tx-modal-hero-sub {
        margin-top: 4px;
        font-size: 12px;
        font-weight: 600;
        color: #3f8447;
    }

    .tx-modal-grid {
        display: grid;
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 16px;
        padding-bottom: 18px;
        border-bottom: 1px solid #edf0ee;
        margin-bottom: 18px;
    }

    .tx-modal-user {
        display: flex;
        align-items: center;
        gap: 10px;
    }

    .tx-modal-section {
        margin-bottom: 18px;
    }

    .tx-modal-store {
        display: flex;
        align-items: center;
        gap: 10px;
    }

    .tx-modal-store-desc {
        margin-top: 2px;
        font-size: 12px;
        color: #58635e;
    }

    .tx-modal-remarks {
        font-size: 13px;
        font-weight: 600;
        color: #26342e;
    }

    .tx-modal-notes {
        margin-top: 6px;
        font-size: 12px;
        line-height: 1.5;
        color: #6c7672;
    }

    .tx-evidence-btn {
        display: inline-flex;
        align-items: center;
        justify-content: space-between;
        gap: 14px;
        max-width: 100%;
        padding: 8px 12px;
        border-radius: 8px;
        border: 1px solid #dce2df;
        background: #f8faf9;
        font-size: 12px;
        font-weight: 600;
        color: #203f3b;
        cursor: pointer;
        transition: background 0.15s ease, border-color 0.15s ease;
    }

    .tx-evidence-btn:hover:not(:disabled) {
        background: #eef5f2;
        border-color: #203f3b;
    }

    .tx-evidence-btn:disabled {
        opacity: 0.65;
        cursor: wait;
    }

    .tx-evidence-left {
        display: inline-flex;
        align-items: center;
        gap: 8px;
        min-width: 0;
    }

    .tx-evidence-name {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .tx-evidence-action {
        display: inline-flex;
        align-items: center;
        gap: 4px;
        padding: 2px 7px;
        border-radius: 6px;
        background: #e6f1ec;
        color: #203f3b;
        font-size: 11px;
        font-weight: 700;
        flex-shrink: 0;
    }

    .tx-evidence-error {
        margin-top: 6px;
        font-size: 11px;
        font-weight: 600;
        color: #b94a42;
    }

    .tx-items-box {
        border: 1px solid #e7ebe9;
        border-radius: 10px;
        background: #fafbfa;
        overflow: hidden;
    }

    .tx-item-row {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        padding: 11px 14px;
        border-bottom: 1px solid #edf0ee;
    }

    .tx-item-row:last-child {
        border-bottom: 0;
    }

    .tx-item-title-line {
        display: flex;
        align-items: center;
        gap: 8px;
        flex-wrap: wrap;
    }

    .tx-item-name {
        font-size: 12px;
        font-weight: 600;
        color: #26342e;
    }

    .tx-item-tag {
        padding: 2px 7px;
        border-radius: 9999px;
        background: #e6f1ec;
        color: #203f3b;
        font-size: 10px;
        font-weight: 600;
    }

    .tx-item-tag.limited {
        background: #fff6dc;
        color: #915f0c;
    }

    .tx-item-qty {
        margin-top: 2px;
        font-size: 11px;
        color: #909893;
    }

    .tx-item-price {
        font-size: 12px;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        color: #34423b;
    }

    .tx-item-price.positive {
        color: #3f8447;
    }

    .tx-modal-actions {
        display: flex;
        justify-content: flex-end;
        margin-top: 8px;
    }

    .tx-modal-done {
        height: 38px;
        padding: 0 18px;
        border: 0;
        border-radius: 8px;
        background: #203f3b;
        color: #ffffff;
        font-size: 12px;
        font-weight: 600;
        cursor: pointer;
    }

    .tx-modal-done:hover {
        background: #2b514c;
    }

    @keyframes txFade {
        from {
            opacity: 0;
        }
    }

    @keyframes txRise {
        from {
            opacity: 0;
            transform: translateY(8px) scale(0.98);
        }
    }

    @media (max-width: 767px) {
        .tx-modal-grid {
            grid-template-columns: 1fr;
        }
    }
</style>
