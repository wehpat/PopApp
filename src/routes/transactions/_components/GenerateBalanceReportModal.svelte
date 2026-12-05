<script lang="ts">
    import type { UserBalanceSummary } from '$lib/stores/transactions.svelte';
    import {
        formatPlainAmount,
        formatSignedAmount,
        getUserMeta,
        type CurrencyCode
    } from '$lib/types/transaction';

    export type ReportFormat = 'PDF' | 'XLSX';

    export type GenerateBalanceReportPayload = {
        format: ReportFormat;
        currency: CurrencyCode;
        userIds: string[];
        users: UserBalanceSummary[];
    };

    type Props = {
        open: boolean;
        users: UserBalanceSummary[];
        currency: CurrencyCode;
        activeUserName?: string;
        onclose: () => void;
        ongenerate?: (payload: GenerateBalanceReportPayload) => void;
    };

    let {
        open,
        users,
        currency,
        activeUserName = 'Current User',
        onclose,
        ongenerate
    }: Props = $props();

    // Only include users that currently have a balance with the active user
    let eligibleUsers = $derived(
        users.filter((u) => u.owesYou > 0 || u.youOwe > 0 || u.netBalance !== 0)
    );

    let selectedUserIds = $state<string[]>([]);
    let selectedFormat = $state<ReportFormat>('PDF');
    let formError = $state<string | null>(null);

    $effect(() => {
        if (open) {
            selectedUserIds = eligibleUsers.map((u) => u.userId);
            selectedFormat = 'PDF';
            formError = null;
        }
    });

    let selectedSet = $derived(new Set(selectedUserIds));
    let selectedUsers = $derived(eligibleUsers.filter((u) => selectedSet.has(u.userId)));
    let allSelected = $derived(
        eligibleUsers.length > 0 && selectedUsers.length === eligibleUsers.length
    );

    let totalOwesYou = $derived(selectedUsers.reduce((sum, u) => sum + u.owesYou, 0));
    let totalYouOwe = $derived(selectedUsers.reduce((sum, u) => sum + u.youOwe, 0));
    let totalNet = $derived(totalOwesYou - totalYouOwe);

    function toggleUser(userId: string) {
        formError = null;
        if (selectedSet.has(userId)) {
            selectedUserIds = selectedUserIds.filter((id) => id !== userId);
        } else {
            selectedUserIds = [...selectedUserIds, userId];
        }
    }

    function toggleSelectAll() {
        formError = null;
        if (allSelected) {
            selectedUserIds = [];
        } else {
            selectedUserIds = eligibleUsers.map((u) => u.userId);
        }
    }

    function handleSubmit(event: SubmitEvent) {
        event.preventDefault();
        if (eligibleUsers.length === 0) {
            formError = 'There are no users with an active balance to generate.';
            return;
        }
        if (selectedUsers.length === 0) {
            formError = 'Select at least one user to include in the report.';
            return;
        }

        ongenerate?.({
            format: selectedFormat,
            currency,
            userIds: selectedUsers.map((u) => u.userId),
            users: selectedUsers
        });
        onclose();
    }

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === 'Escape' && open) {
            onclose();
        }
    }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
    <div class="gen-modal-backdrop" role="presentation">
        <div
            class="gen-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="gen-modal-title"
        >
            <div class="gen-modal-top">
                <div>
                    <p class="gen-modal-kicker">Balance Statement · {activeUserName}</p>
                    <h2 id="gen-modal-title" class="gen-modal-title">Generate Balance Report</h2>
                </div>
                <button
                    type="button"
                    class="gen-modal-close"
                    aria-label="Close generate balance report modal"
                    onclick={onclose}
                >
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
                        <path d="M18 6 6 18M6 6l12 12" />
                    </svg>
                </button>
            </div>

            <form class="gen-form" onsubmit={handleSubmit}>
                <div class="gen-section">
                    <div class="gen-section-head">
                        <div>
                            <span class="gen-label">Users Involved</span>
                            <p class="gen-hint">
                                Only users with an active balance (owes you or you owe) are listed.
                            </p>
                        </div>
                        {#if eligibleUsers.length > 0}
                            <button
                                type="button"
                                class="gen-select-all-btn"
                                onclick={toggleSelectAll}
                            >
                                {allSelected ? 'Clear all' : 'Select all'}
                            </button>
                        {/if}
                    </div>

                    {#if eligibleUsers.length === 0}
                        <div class="gen-empty">
                            No users currently have an outstanding balance with {activeUserName}.
                        </div>
                    {:else}
                        <div class="gen-user-list" role="group" aria-label="Users with active balance">
                            {#each eligibleUsers as user (user.userId)}
                                {@const meta = getUserMeta(user.userName)}
                                {@const checked = selectedSet.has(user.userId)}
                                <label class="gen-user-row" class:checked>
                                    <input
                                        type="checkbox"
                                        class="gen-checkbox"
                                        {checked}
                                        onchange={() => toggleUser(user.userId)}
                                    />
                                    <span
                                        class="gen-avatar"
                                        style:background={meta.avatarBg}
                                        style:color={meta.avatarColor}
                                    >
                                        {meta.initials}
                                    </span>
                                    <div class="gen-user-info">
                                        <span class="gen-user-name">{user.userName}</span>
                                        <span class="gen-user-sub">
                                            Owes you: {formatPlainAmount(user.owesYou, currency)} · You owe: {formatPlainAmount(user.youOwe, currency)}
                                        </span>
                                    </div>
                                    <span
                                        class="gen-net-pill"
                                        class:positive={user.netBalance > 0}
                                        class:negative={user.netBalance < 0}
                                    >
                                        {#if user.netBalance > 0}
                                            {formatSignedAmount(user.netBalance, 1, currency)}
                                        {:else if user.netBalance < 0}
                                            {formatSignedAmount(user.netBalance, -1, currency)}
                                        {:else}
                                            Even
                                        {/if}
                                    </span>
                                </label>
                            {/each}
                        </div>
                    {/if}
                </div>

                <div class="gen-section">
                    <span class="gen-label">Export Format</span>
                    <div class="gen-format-grid" role="radiogroup" aria-label="Export file format">
                        <button
                            type="button"
                            class="gen-format-card"
                            class:active={selectedFormat === 'PDF'}
                            role="radio"
                            aria-checked={selectedFormat === 'PDF'}
                            onclick={() => (selectedFormat = 'PDF')}
                        >
                            <span class="gen-format-badge">PDF</span>
                            <span class="gen-format-text">
                                <span class="gen-format-title">PDF Document</span>
                                <span class="gen-format-desc">Printable balance summary (.pdf)</span>
                            </span>
                        </button>

                        <button
                            type="button"
                            class="gen-format-card"
                            class:active={selectedFormat === 'XLSX'}
                            role="radio"
                            aria-checked={selectedFormat === 'XLSX'}
                            onclick={() => (selectedFormat = 'XLSX')}
                        >
                            <span class="gen-format-badge xlsx">XLSX</span>
                            <span class="gen-format-text">
                                <span class="gen-format-title">Excel Workbook</span>
                                <span class="gen-format-desc">Structured spreadsheet (.xlsx)</span>
                            </span>
                        </button>
                    </div>
                </div>

                {#if selectedUsers.length > 0}
                    <div class="gen-preview-bar">
                        <div class="gen-preview-item">
                            <span class="gen-preview-label">Selected</span>
                            <span class="gen-preview-value">
                                {selectedUsers.length} {selectedUsers.length === 1 ? 'user' : 'users'}
                            </span>
                        </div>
                        <div class="gen-preview-item">
                            <span class="gen-preview-label">Total Owes You</span>
                            <span class="gen-preview-value positive">
                                {formatPlainAmount(totalOwesYou, currency)}
                            </span>
                        </div>
                        <div class="gen-preview-item">
                            <span class="gen-preview-label">Total You Owe</span>
                            <span class="gen-preview-value negative">
                                {formatPlainAmount(totalYouOwe, currency)}
                            </span>
                        </div>
                        <div class="gen-preview-item">
                            <span class="gen-preview-label">Net</span>
                            <span
                                class="gen-preview-value"
                                class:positive={totalNet > 0}
                                class:negative={totalNet < 0}
                            >
                                {#if totalNet > 0}
                                    {formatSignedAmount(totalNet, 1, currency)}
                                {:else if totalNet < 0}
                                    {formatSignedAmount(Math.abs(totalNet), -1, currency)}
                                {:else}
                                    {formatPlainAmount(0, currency)}
                                {/if}
                            </span>
                        </div>
                    </div>
                {/if}

                {#if formError}
                    <p class="gen-error" role="alert">{formError}</p>
                {/if}

                <div class="gen-modal-actions">
                    <button type="button" class="gen-cancel-btn" onclick={onclose}>
                        Cancel
                    </button>
                    <button
                        type="submit"
                        class="gen-submit-btn"
                        disabled={eligibleUsers.length === 0 || selectedUsers.length === 0}
                    >
                        Generate {selectedFormat}
                    </button>
                </div>
            </form>
        </div>
    </div>
{/if}

<style>
    .gen-modal-backdrop {
        position: fixed;
        inset: 0;
        z-index: 60;
        display: flex;
        align-items: center;
        justify-content: center;
        padding: 20px;
        background: rgba(17, 29, 25, 0.52);
        backdrop-filter: blur(4px);
    }

    .gen-modal {
        width: 100%;
        max-width: 560px;
        max-height: 90vh;
        overflow-y: auto;
        border-radius: 18px;
        border: 1px solid #dfe4e1;
        background: #ffffff;
        padding: 22px;
        box-shadow: 0 24px 60px rgba(15, 29, 24, 0.22);
    }

    .gen-modal-top {
        display: flex;
        align-items: flex-start;
        justify-content: space-between;
        gap: 12px;
        margin-bottom: 18px;
    }

    .gen-modal-kicker {
        font-size: 11px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.06em;
        color: #5b6d65;
    }

    .gen-modal-title {
        margin-top: 2px;
        font-size: 18px;
        font-weight: 700;
        color: #17251f;
        letter-spacing: -0.02em;
    }

    .gen-modal-close {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 32px;
        height: 32px;
        border-radius: 9px;
        border: 1px solid #dfe4e1;
        background: #ffffff;
        color: #526059;
        cursor: pointer;
        flex-shrink: 0;
        transition: background 0.15s ease, border-color 0.15s ease;
    }

    .gen-modal-close:hover {
        background: #f3f7f5;
        border-color: #203f3b;
        color: #17251f;
    }

    .gen-form {
        display: flex;
        flex-direction: column;
        gap: 16px;
    }

    .gen-section {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .gen-section-head {
        display: flex;
        align-items: flex-start;
        justify-content: space-between;
        gap: 12px;
    }

    .gen-label {
        font-size: 13px;
        font-weight: 700;
        color: #1c2c25;
    }

    .gen-hint {
        margin-top: 2px;
        font-size: 11.5px;
        color: #6b7871;
    }

    .gen-select-all-btn {
        height: 28px;
        padding: 0 10px;
        border-radius: 8px;
        border: 1px solid #cfd9d4;
        background: #ffffff;
        color: #203f3b;
        font-size: 11.5px;
        font-weight: 600;
        white-space: nowrap;
        cursor: pointer;
        transition: background 0.15s ease, border-color 0.15s ease;
    }

    .gen-select-all-btn:hover {
        background: #f3f8f5;
        border-color: #203f3b;
    }

    .gen-empty {
        padding: 20px 14px;
        border-radius: 12px;
        border: 1px dashed #cfd9d4;
        background: #fafcfb;
        text-align: center;
        font-size: 13px;
        color: #6d7b74;
    }

    .gen-user-list {
        display: flex;
        flex-direction: column;
        gap: 8px;
        max-height: 240px;
        overflow-y: auto;
        padding-right: 2px;
    }

    .gen-user-row {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 10px 12px;
        border-radius: 12px;
        border: 1px solid #e3e8e5;
        background: #fafcfb;
        cursor: pointer;
        transition: border-color 0.15s ease, background 0.15s ease;
    }

    .gen-user-row:hover {
        border-color: #b7c8c0;
        background: #ffffff;
    }

    .gen-user-row.checked {
        border-color: #203f3b;
        background: #f4f9f6;
    }

    .gen-checkbox {
        width: 16px;
        height: 16px;
        accent-color: #203f3b;
        cursor: pointer;
        flex-shrink: 0;
    }

    .gen-avatar {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 30px;
        height: 30px;
        border-radius: 50%;
        color: #ffffff;
        font-size: 11px;
        font-weight: 700;
        flex-shrink: 0;
    }

    .gen-user-info {
        display: flex;
        flex-direction: column;
        min-width: 0;
        flex: 1;
    }

    .gen-user-name {
        font-size: 13px;
        font-weight: 700;
        color: #17251f;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .gen-user-sub {
        margin-top: 1px;
        font-size: 11.5px;
        color: #6b7871;
    }

    .gen-net-pill {
        flex-shrink: 0;
        border-radius: 999px;
        padding: 3px 9px;
        font-size: 11px;
        font-weight: 700;
        background: #eef2ef;
        color: #4b5a52;
        font-variant-numeric: tabular-nums;
    }

    .gen-net-pill.positive {
        background: #e8f5ee;
        color: #15803d;
    }

    .gen-net-pill.negative {
        background: #fdecec;
        color: #b91c1c;
    }

    .gen-format-grid {
        display: grid;
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 10px;
    }

    .gen-format-card {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 11px 12px;
        border-radius: 12px;
        border: 1px solid #dfe4e1;
        background: #ffffff;
        text-align: left;
        cursor: pointer;
        transition: border-color 0.15s ease, background 0.15s ease, box-shadow 0.15s ease;
    }

    .gen-format-card:hover {
        border-color: #203f3b;
        background: #f8fbf9;
    }

    .gen-format-card.active {
        border-color: #203f3b;
        background: #edf6f1;
        box-shadow: 0 0 0 1px #203f3b;
    }

    .gen-format-badge {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 40px;
        height: 32px;
        border-radius: 8px;
        background: #fdecec;
        color: #b91c1c;
        font-size: 11px;
        font-weight: 800;
        letter-spacing: 0.04em;
        flex-shrink: 0;
    }

    .gen-format-badge.xlsx {
        background: #e8f5ee;
        color: #15803d;
    }

    .gen-format-text {
        display: flex;
        flex-direction: column;
        min-width: 0;
    }

    .gen-format-title {
        font-size: 13px;
        font-weight: 700;
        color: #17251f;
    }

    .gen-format-desc {
        font-size: 11px;
        color: #6b7871;
    }

    .gen-preview-bar {
        display: grid;
        grid-template-columns: repeat(4, minmax(0, 1fr));
        gap: 8px;
        padding: 10px 12px;
        border-radius: 12px;
        border: 1px solid #e3e8e5;
        background: #f8fbf9;
    }

    .gen-preview-item {
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .gen-preview-label {
        font-size: 10.5px;
        font-weight: 600;
        color: #6f7c75;
    }

    .gen-preview-value {
        font-size: 12.5px;
        font-weight: 700;
        color: #17251f;
        font-variant-numeric: tabular-nums;
    }

    .gen-preview-value.positive {
        color: #15803d;
    }

    .gen-preview-value.negative {
        color: #b91c1c;
    }

    .gen-error {
        font-size: 12px;
        font-weight: 600;
        color: #b91c1c;
    }

    .gen-modal-actions {
        display: flex;
        align-items: center;
        justify-content: flex-end;
        gap: 10px;
        padding-top: 4px;
    }

    .gen-cancel-btn {
        height: 36px;
        padding: 0 14px;
        border-radius: 10px;
        border: 1px solid #cfd9d4;
        background: #ffffff;
        color: #203f3b;
        font-size: 13px;
        font-weight: 600;
        cursor: pointer;
    }

    .gen-cancel-btn:hover {
        background: #f3f7f5;
    }

    .gen-submit-btn {
        height: 36px;
        padding: 0 16px;
        border-radius: 10px;
        border: 1px solid #203f3b;
        background: #203f3b;
        color: #ffffff;
        font-size: 13px;
        font-weight: 600;
        cursor: pointer;
        transition: background 0.15s ease;
    }

    .gen-submit-btn:hover:not(:disabled) {
        background: #18312e;
    }

    .gen-submit-btn:disabled {
        opacity: 0.5;
        cursor: not-allowed;
    }

    @media (max-width: 560px) {
        .gen-format-grid {
            grid-template-columns: 1fr;
        }

        .gen-preview-bar {
            grid-template-columns: repeat(2, minmax(0, 1fr));
        }
    }
</style>
