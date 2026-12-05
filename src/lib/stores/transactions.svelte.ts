import { invoke } from '@tauri-apps/api/core';
import { accountsStore } from '$lib/stores/accounts.svelte';
import {
    fromMinorUnits,
    getUserMeta,
    type CurrencyCode,
    type DebtSummary,
    type LineItem,
    type PartialPayment,
    type PersonBreakdown,
    type RoleLabel,
    type StoreId,
    type Transaction,
    type TransactionSplit,
    type TxStatus,
    type TxType
} from '$lib/types/transaction';

export interface UploadDataInputPayload {
    transaction_date_ymd: string;
    original_filename: string;
    file_bytes: number[];
}

export interface UploadDataResponse {
    transaction_id: string;
    evidence_file_path: string;
}

export interface SplitInputPayload {
    user_id: string;
    user_name: string;
    owed_amount: number;
    paid_amount: number;
}

export interface CreateTransactionInputPayload {
    transaction_id?: string | null;
    evidence_file_path?: string | null;
    amount: number;
    original_amount?: number | null;
    currency: CurrencyCode;
    sign: 1 | -1;
    payor_share: number;
    role_label: RoleLabel;
    primary_user_id: string;
    primary_user_name: string;
    created_by: string;
    transaction_type: TxType;
    transaction_status: TxStatus;
    store_id?: string | null;
    store_name?: string | null;
    remarks: string;
    notes?: string | null;
    items?: unknown[] | null;
    debt_summary?: Record<string, { name: string; amount: number }> | null;
    partial_payments?: unknown[] | null;
    splits: SplitInputPayload[];
    transaction_date_ymd: string;
    transaction_date: number;
}

export interface TransactionSplitRecord {
    id: string;
    transaction_id: string;
    user_id: string;
    user_name: string;
    owed_amount: number;
    paid_amount: number;
    is_paid: boolean;
}

export interface FifoSettlementSummary {
    allocations_created: number;
    total_allocated_minor: number;
    affected_transaction_ids: string[];
}

export interface TransactionRecord {
    id: string;
    amount: number;
    original_amount: number | null;
    paid_amount: number;
    currency: string;
    sign: number;
    payor_share: number;
    role_label: string;
    primary_user_id: string;
    primary_user_name: string;
    created_by: string;
    transaction_type: string;
    transaction_status: string;
    store_id: string | null;
    store_name: string | null;
    remarks: string;
    notes: string | null;
    evidence_file_path: string | null;
    items: unknown;
    debt_summary: unknown;
    partial_payments: unknown;
    transaction_date: number;
    created_at: number;
    updated_at: number;
    splits: TransactionSplitRecord[];
    allocations_total: number;
}

export interface CreateTransactionResponse {
    transaction: TransactionRecord;
    fifo_summary: FifoSettlementSummary;
}

export interface DeleteTransactionsResponse {
    deleted_ids: string[];
    deleted_count: number;
    evidence_files_deleted: number;
}

export interface UserBalanceSummaryRecord {
    user_id: string;
    user_name: string;
    owes_you: number;
    you_owe: number;
    net_balance: number;
    unpaid_count: number;
}

export interface TransactionDashboardSummaryRecord {
    current_user_id: string;
    currency: string;
    available_currencies: string[];
    total_owed_to_you: number;
    total_you_owe: number;
    net_debt_position: number;
    total_income: number;
    total_expenses: number;
    total_investment: number;
    total_payments_received: number;
    total_payments_made: number;
    debtors_count: number;
    creditors_count: number;
    user_summaries: UserBalanceSummaryRecord[];
}

export interface UserBalanceSummary {
    userId: string;
    userName: string;
    owesYou: number;
    youOwe: number;
    netBalance: number;
    unpaidCount: number;
}

export interface TransactionDashboardSummary {
    currentUserId: string;
    currency: CurrencyCode;
    availableCurrencies: CurrencyCode[];
    totalOwedToYou: number;
    totalYouOwe: number;
    netDebtPosition: number;
    totalIncome: number;
    totalExpenses: number;
    totalInvestment: number;
    totalPaymentsReceived: number;
    totalPaymentsMade: number;
    debtorsCount: number;
    creditorsCount: number;
    userSummaries: UserBalanceSummary[];
}

export type SaveStage = 'uploading' | 'saving';

function formatEpochDate(epochMs: number): string {
    const dt = new Date(epochMs);
    if (Number.isNaN(dt.getTime())) return '';
    return dt.toLocaleDateString('en-US', {
        month: 'short',
        day: 'numeric',
        year: 'numeric'
    });
}

function formatEpochTime(epochMs: number): string {
    const dt = new Date(epochMs);
    if (Number.isNaN(dt.getTime())) return '';
    return dt.toLocaleTimeString('en-US', {
        hour: 'numeric',
        minute: '2-digit',
        hour12: true
    });
}

function parseCurrency(raw: string): CurrencyCode {
    if (raw === 'USD' || raw === 'EUR' || raw === 'PHP') return raw;
    return 'PHP';
}

function parseStatus(raw: string): TxStatus {
    if (raw === 'Settled' || raw === 'Unpaid' || raw === 'Partial') return raw;
    return 'Unpaid';
}

function mapItemsFromMinor(raw: unknown): LineItem[] | undefined {
    if (!Array.isArray(raw) || raw.length === 0) return undefined;
    return raw.map((entry, idx) => {
        const obj = (entry ?? {}) as Record<string, unknown>;
        return {
            id: typeof obj.id === 'string' ? obj.id : `itm-${idx}`,
            name: typeof obj.name === 'string' ? obj.name : 'Item',
            qty: typeof obj.qty === 'number' ? obj.qty : 1,
            price: typeof obj.price === 'number' ? fromMinorUnits(obj.price) : 0,
            assignedUsers: Array.isArray(obj.assignedUsers)
                ? obj.assignedUsers.filter((u): u is string => typeof u === 'string')
                : []
        };
    });
}

function mapDebtSummaryFromMinor(raw: unknown): DebtSummary | undefined {
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return undefined;
    const entries = Object.entries(raw as Record<string, unknown>);
    if (entries.length === 0) return undefined;

    const result: DebtSummary = {};
    for (const [key, val] of entries) {
        if (val && typeof val === 'object') {
            const obj = val as Record<string, unknown>;
            result[key] = {
                name: typeof obj.name === 'string' ? obj.name : key,
                amount: typeof obj.amount === 'number' ? fromMinorUnits(obj.amount) : 0
            };
        } else if (typeof val === 'number') {
            result[key] = {
                name: key,
                amount: fromMinorUnits(val)
            };
        }
    }
    return Object.keys(result).length > 0 ? result : undefined;
}

function mapPartialPaymentsFromMinor(raw: unknown): PartialPayment[] | undefined {
    if (!Array.isArray(raw) || raw.length === 0) return undefined;
    return raw.map((entry, idx) => {
        const obj = (entry ?? {}) as Record<string, unknown>;
        return {
            id: typeof obj.id === 'string' ? obj.id : `pp-${idx}`,
            user: typeof obj.user === 'string' ? obj.user : '',
            method: obj.method === 'Offset' ? 'Offset' : 'Money',
            amount: typeof obj.amount === 'number' ? fromMinorUnits(obj.amount) : 0,
            note: typeof obj.note === 'string' && obj.note.trim() ? obj.note : undefined
        };
    });
}

function extractFilename(path: string | null): string | undefined {
    if (!path) return undefined;
    const parts = path.split(/[\\/]/);
    return parts[parts.length - 1] || path;
}

export function mapRecordToTransaction(rec: TransactionRecord): Transaction {
    const activeId = accountsStore.activeUser?.id;
    const isSelf =
        rec.primary_user_name === 'You' ||
        (activeId !== undefined && rec.primary_user_id === activeId && rec.role_label === 'Paid by');
    const meta = getUserMeta(isSelf ? 'You' : rec.primary_user_name || rec.primary_user_id);

    const splits: TransactionSplit[] = (rec.splits ?? []).map((s) => ({
        id: s.id,
        transactionId: s.transaction_id,
        userId: s.user_id,
        userName: s.user_name,
        owedAmount: fromMinorUnits(s.owed_amount),
        paidAmount: fromMinorUnits(s.paid_amount),
        isPaid: s.is_paid
    }));

    const hasSplits = splits.length > 0;
    const splitWith = hasSplits ? splits.map((s) => s.userName) : undefined;
    const personShares: PersonBreakdown[] | undefined = hasSplits
        ? splits.map((s) => ({
              user: s.userName,
              amount: Math.max(0, Number((s.owedAmount - s.paidAmount).toFixed(2)))
          }))
        : undefined;

    return {
        id: rec.id,
        user: isSelf ? 'You' : meta.name,
        primaryUserId: rec.primary_user_id,
        createdBy: rec.created_by,
        initials: meta.initials,
        avatarBg: meta.avatarBg,
        avatarColor: meta.avatarColor,
        roleLabel: rec.role_label as RoleLabel,
        splitWith,
        personShares,
        payorShare: hasSplits ? fromMinorUnits(rec.payor_share) : undefined,
        splits: hasSplits ? splits : undefined,
        debt_summary: mapDebtSummaryFromMinor(rec.debt_summary),
        date: formatEpochDate(rec.transaction_date),
        time: formatEpochTime(rec.transaction_date),
        transactionDateMs: rec.transaction_date,
        type: rec.transaction_type as TxType,
        storeId: (rec.store_id ?? undefined) as StoreId | undefined,
        storeName: rec.store_name ?? undefined,
        remarks: rec.remarks,
        notes: rec.notes ?? undefined,
        evidenceName: extractFilename(rec.evidence_file_path),
        evidenceFilePath: rec.evidence_file_path ?? undefined,
        items: mapItemsFromMinor(rec.items),
        currency: parseCurrency(rec.currency),
        amount: fromMinorUnits(rec.amount),
        originalAmount:
            rec.original_amount !== null && rec.original_amount !== undefined
                ? fromMinorUnits(rec.original_amount)
                : undefined,
        paidAmount: fromMinorUnits(rec.paid_amount),
        allocationsTotal: fromMinorUnits(rec.allocations_total),
        partialPayments: mapPartialPaymentsFromMinor(rec.partial_payments),
        sign: rec.sign >= 0 ? 1 : -1,
        status: parseStatus(rec.transaction_status)
    };
}

export function mapDashboardSummaryRecord(
    rec: TransactionDashboardSummaryRecord
): TransactionDashboardSummary {
    const availableCurrencies = rec.available_currencies.map(parseCurrency);
    const uniqueCurrencies = Array.from(new Set(availableCurrencies));

    return {
        currentUserId: rec.current_user_id,
        currency: parseCurrency(rec.currency),
        availableCurrencies: uniqueCurrencies.length > 0 ? uniqueCurrencies : [parseCurrency(rec.currency)],
        totalOwedToYou: fromMinorUnits(rec.total_owed_to_you),
        totalYouOwe: fromMinorUnits(rec.total_you_owe),
        netDebtPosition: fromMinorUnits(rec.net_debt_position),
        totalIncome: fromMinorUnits(rec.total_income),
        totalExpenses: fromMinorUnits(rec.total_expenses),
        totalInvestment: fromMinorUnits(rec.total_investment),
        totalPaymentsReceived: fromMinorUnits(rec.total_payments_received),
        totalPaymentsMade: fromMinorUnits(rec.total_payments_made),
        debtorsCount: rec.debtors_count,
        creditorsCount: rec.creditors_count,
        userSummaries: (rec.user_summaries ?? []).map((u) => ({
            userId: u.user_id,
            userName: u.user_name,
            owesYou: fromMinorUnits(u.owes_you),
            youOwe: fromMinorUnits(u.you_owe),
            netBalance: fromMinorUnits(u.net_balance),
            unpaidCount: u.unpaid_count
        }))
    };
}

class TransactionsStore {
    transactions = $state<Transaction[]>([]);
    dashboardSummary = $state<TransactionDashboardSummary | null>(null);
    dashboardLoading = $state(false);
    selectedDashboardCurrency = $state<CurrencyCode | null>(null);
    loading = $state(false);
    initialized = $state(false);
    loadedUserId = $state<string | null>(null);
    private inFlightUserId: string | null = null;
    reconciling = $state(false);
    deleting = $state(false);
    error = $state<string | null>(null);

    async loadDashboardSummary(
        currentUserId?: string | null,
        currency?: CurrencyCode | null
    ): Promise<void> {
        const uid = (currentUserId ?? accountsStore.activeUser?.id ?? '').trim();
        const curr = currency === undefined ? this.selectedDashboardCurrency : currency;
        if (currency !== undefined) {
            this.selectedDashboardCurrency = currency;
        }

        if (!uid) {
            this.dashboardSummary = null;
            return;
        }

        this.dashboardLoading = true;
        try {
            const record = await invoke<TransactionDashboardSummaryRecord>(
                'get_transaction_dashboard_summary',
                {
                    currentUserId: uid,
                    currency: curr ?? null
                }
            );
            this.dashboardSummary = mapDashboardSummaryRecord(record);
        } catch (err) {
            console.error('Failed to fetch transaction dashboard summary from SQLite:', err);
        } finally {
            this.dashboardLoading = false;
        }
    }

    async init(force = false, activeUserId?: string | null): Promise<void> {
        const uid = (activeUserId ?? accountsStore.activeUser?.id ?? '').trim();
        if (!uid) {
            this.transactions = [];
            this.loadedUserId = null;
            this.initialized = true;
            return;
        }

        if (!force && ((this.initialized && this.loadedUserId === uid) || this.inFlightUserId === uid)) {
            return;
        }
        this.inFlightUserId = uid;
        this.loading = true;
        this.error = null;

        try {
            const records = await invoke<TransactionRecord[]>('get_transactions', {
                activeUserId: uid
            });
            this.transactions = records.map(mapRecordToTransaction);
            this.loadedUserId = uid;
            this.initialized = true;
            await this.loadDashboardSummary(uid);
        } catch (err) {
            const message = err instanceof Error ? err.message : String(err);
            console.error('Failed to fetch transactions from SQLite:', err);
            this.error = message;
        } finally {
            if (this.inFlightUserId === uid) {
                this.inFlightUserId = null;
            }
            this.loading = false;
        }
    }

    async refresh(): Promise<void> {
        await this.init(true, accountsStore.activeUser?.id);
    }

    async uploadEvidence(input: {
        transactionDateYmd: string;
        file: File;
    }): Promise<UploadDataResponse> {
        const buffer = await input.file.arrayBuffer();
        const fileBytes = Array.from(new Uint8Array(buffer));

        return await invoke<UploadDataResponse>('upload_data', {
            payload: {
                transaction_date_ymd: input.transactionDateYmd,
                original_filename: input.file.name,
                file_bytes: fileBytes
            } satisfies UploadDataInputPayload
        });
    }

    async createTransaction(
        payload: CreateTransactionInputPayload,
        options?: {
            evidenceFile?: File | null;
            onStageChange?: (stage: SaveStage) => void;
        }
    ): Promise<CreateTransactionResponse> {
        const finalPayload: CreateTransactionInputPayload = { ...payload };

        // Step 1 (Upload-First): If an evidence file is attached, upload_data must succeed first
        // before create_transaction is invoked.
        if (options?.evidenceFile) {
            options.onStageChange?.('uploading');
            const uploaded = await this.uploadEvidence({
                transactionDateYmd: payload.transaction_date_ymd,
                file: options.evidenceFile
            });
            finalPayload.transaction_id = uploaded.transaction_id;
            finalPayload.evidence_file_path = uploaded.evidence_file_path;
        }

        // Step 2: Persist transaction + splits + inline FIFO atomically in SQLite
        options?.onStageChange?.('saving');
        const response = await invoke<CreateTransactionResponse>('create_transaction', {
            payload: finalPayload
        });

        await this.refresh();
        return response;
    }

    async runFifoSettlement(
        userId?: string,
        currency?: string
    ): Promise<FifoSettlementSummary> {
        this.reconciling = true;
        this.error = null;

        try {
            const summary = await invoke<FifoSettlementSummary>('run_fifo_settlement', {
                userId: userId ?? null,
                currency: currency ?? null
            });
            await this.refresh();
            return summary;
        } catch (err) {
            this.error = err instanceof Error ? err.message : String(err);
            throw err;
        } finally {
            this.reconciling = false;
        }
    }

    async openEvidence(transactionId: string): Promise<void> {
        await invoke('open_transaction_evidence', {
            transactionId
        });
    }

    async deleteTransactions(transactionIds: string[]): Promise<DeleteTransactionsResponse> {
        this.deleting = true;
        this.error = null;

        try {
            const response = await invoke<DeleteTransactionsResponse>('delete_transactions', {
                transactionIds
            });
            await this.refresh();
            return response;
        } catch (err) {
            this.error = err instanceof Error ? err.message : String(err);
            throw err;
        } finally {
            this.deleting = false;
        }
    }
}

export const transactionsStore = new TransactionsStore();
