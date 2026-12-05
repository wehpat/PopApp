import type { IconName } from '$lib/components/Icon.svelte';
import { accountsStore, getAvatarColor, getInitials } from '$lib/stores/accounts.svelte';

export type CurrencyCode = 'PHP' | 'USD' | 'EUR';
export type RoleLabel = 'Paid by' | 'Owes you' | 'You owe' | 'Income' | 'Investment';
export type TxType =
	| 'Grocery'
	| 'Food & Drinks'
	| 'Transportation'
	| 'Medicine'
	| 'Bills'
	| 'Subscriptions'
	| 'Electronics'
	| 'Investment'
	| 'Income'
	| 'Payment'
	| 'Others';

export type TxTypeOption = {
	id: TxType;
	label: string;
	icon: IconName;
};

export const TX_TYPE_OPTIONS: TxTypeOption[] = [
	{ id: 'Grocery', label: 'Grocery', icon: 'cart' },
	{ id: 'Food & Drinks', label: 'Food & Drinks', icon: 'utensils' },
	{ id: 'Transportation', label: 'Transportation', icon: 'car' },
	{ id: 'Medicine', label: 'Medicine', icon: 'pill' },
	{ id: 'Bills', label: 'Bills', icon: 'receipt' },
	{ id: 'Subscriptions', label: 'Subscriptions', icon: 'repeat' },
	{ id: 'Electronics', label: 'Electronics', icon: 'electronics' },
	{ id: 'Investment', label: 'Investment', icon: 'trend' },
	{ id: 'Income', label: 'Income', icon: 'coins' },
	{ id: 'Payment', label: 'Payment', icon: 'wallet' },
	{ id: 'Others', label: 'Others', icon: 'grid' }
];

export type TxStatus = 'Settled' | 'Unpaid' | 'Partial';

export type LineItem = {
    id: string;
    name: string;
    qty: number;
    price: number;
    assignedUsers: string[]; // Empty = split evenly among ALL participants; non-empty = split evenly only among tagged users
};

export type PersonBreakdown = {
    user: string;
    amount: number;
};

export type DebtSummaryEntry = {
    name: string;
    amount: number;
};

export type DebtSummary = Record<string, DebtSummaryEntry>;

export type PartialPaymentMethod = 'Money' | 'Offset';

export type PartialPayment = {
    id: string;
    user: string;
    method: PartialPaymentMethod;
    amount: number;
    note?: string;
};

export type TransactionSplit = {
    id: string;
    transactionId: string;
    userId: string;
    userName: string;
    owedAmount: number;
    paidAmount: number;
    isPaid: boolean;
};

export type StoreId =
	| 'sm'
	| 'dali'
	| 'snr'
	| 'landers'
	| 'puregold'
	| 'foodpanda'
	| 'grab'
	| 'mp2'
	| 'gotyme'
	| 'stocks'
	| 'salary'
	| 'freelance'
	| 'bank'
	| 'public_transpo'
	| 'indrive'
	| 'gsm'
	| 'watsons'
	| 'mercury'
	| 'generika'
	| 'netflix'
	| 'spotify'
	| 'youtube'
	| 'icloud'
	| 'meralco'
	| 'maynilad'
	| 'pldt'
	| 'smart'
	| 'globe'
	| 'gcash'
	| 'laptop'
	| 'phone'
	| 'computer'
	| 'other';

export type StorePreset = {
	id: StoreId;
	name: string;
	category: string;
	defaultType: TxType;
	types: TxType[];
};

export const STORE_PRESETS: StorePreset[] = [
	// Grocery
	{ id: 'sm', name: 'SM', category: 'Supermarket / Store', defaultType: 'Grocery', types: ['Grocery'] },
	{ id: 'dali', name: 'Dali', category: 'Everyday Grocery', defaultType: 'Grocery', types: ['Grocery'] },
	{ id: 'snr', name: 'S&R', category: 'Membership Shopping', defaultType: 'Grocery', types: ['Grocery'] },
	{ id: 'landers', name: 'Landers', category: 'Membership Shopping', defaultType: 'Grocery', types: ['Grocery'] },
	{ id: 'puregold', name: 'Puregold', category: 'Supermarket / Grocery', defaultType: 'Grocery', types: ['Grocery'] },

	// Food & Drinks
	{ id: 'foodpanda', name: 'foodpanda', category: 'Food Delivery', defaultType: 'Food & Drinks', types: ['Food & Drinks'] },
	{ id: 'grab', name: 'Grab', category: 'Food / Ride', defaultType: 'Food & Drinks', types: ['Food & Drinks', 'Transportation'] },

	// Transportation
	{ id: 'public_transpo', name: 'Public Transpo', category: 'Jeep / Bus / Train', defaultType: 'Transportation', types: ['Transportation'] },
	{ id: 'indrive', name: 'inDrive', category: 'Ride Hailing', defaultType: 'Transportation', types: ['Transportation'] },
	{ id: 'gsm', name: 'GSM', category: 'Teal Electric Vehicle', defaultType: 'Transportation', types: ['Transportation'] },

	// Medicine
	{ id: 'watsons', name: 'Watsons', category: 'Pharmacy & Wellness', defaultType: 'Medicine', types: ['Medicine'] },
	{ id: 'mercury', name: 'Mercury Drug', category: 'Pharmacy', defaultType: 'Medicine', types: ['Medicine'] },
	{ id: 'generika', name: 'Generika', category: 'Generic Pharmacy', defaultType: 'Medicine', types: ['Medicine'] },

	// Investment
	{ id: 'mp2', name: 'MP2', category: 'Pag-IBIG MP2 Savings', defaultType: 'Investment', types: ['Investment'] },
	{ id: 'gotyme', name: 'GoTyme', category: 'High-Yield Savings', defaultType: 'Investment', types: ['Investment'] },
	{ id: 'stocks', name: 'Stocks / ETF', category: 'Brokerage / Equity', defaultType: 'Investment', types: ['Investment'] },

	// Income
	{ id: 'salary', name: 'Salary', category: 'Payroll / Paycheck', defaultType: 'Income', types: ['Income'] },
	{ id: 'freelance', name: 'Freelance', category: 'Client / Project Pay', defaultType: 'Income', types: ['Income'] },
	{ id: 'bank', name: 'Bank Transfer', category: 'Direct Deposit / Transfer', defaultType: 'Income', types: ['Income', 'Payment'] },

	// Subscriptions
	{ id: 'netflix', name: 'Netflix', category: 'Video Streaming', defaultType: 'Subscriptions', types: ['Subscriptions'] },
	{ id: 'spotify', name: 'Spotify', category: 'Music & Podcasts', defaultType: 'Subscriptions', types: ['Subscriptions'] },
	{ id: 'youtube', name: 'YouTube', category: 'YouTube Premium', defaultType: 'Subscriptions', types: ['Subscriptions'] },
	{ id: 'icloud', name: 'iCloud', category: 'Cloud Storage / Apps', defaultType: 'Subscriptions', types: ['Subscriptions'] },

	// Bills & Payments
	{ id: 'meralco', name: 'Meralco', category: 'Electric Utility', defaultType: 'Bills', types: ['Bills', 'Payment'] },
	{ id: 'maynilad', name: 'Maynilad', category: 'Water Utility', defaultType: 'Bills', types: ['Bills', 'Payment'] },
	{ id: 'pldt', name: 'PLDT', category: 'Fiber / Telecom', defaultType: 'Bills', types: ['Bills', 'Payment'] },
	{ id: 'smart', name: 'Smart', category: 'Mobile / Load', defaultType: 'Bills', types: ['Bills', 'Payment'] },
	{ id: 'globe', name: 'Globe', category: 'Fiber / Mobile', defaultType: 'Bills', types: ['Bills', 'Payment'] },
	{ id: 'gcash', name: 'GCash', category: 'E-Wallet Transfer', defaultType: 'Bills', types: ['Bills', 'Income', 'Payment'] },

	// Electronics
	{ id: 'laptop', name: 'Laptop', category: 'Laptop / Notebook', defaultType: 'Electronics', types: ['Electronics'] },
	{ id: 'phone', name: 'Phone', category: 'Smartphone / Mobile', defaultType: 'Electronics', types: ['Electronics'] },
	{ id: 'computer', name: 'Computer', category: 'Desktop / PC', defaultType: 'Electronics', types: ['Electronics'] },

	// Fallback
	{ id: 'other', name: 'Others', category: 'Custom Store / Merchant', defaultType: 'Grocery', types: ['Grocery', 'Food & Drinks', 'Transportation', 'Medicine', 'Bills', 'Subscriptions', 'Electronics', 'Investment', 'Income', 'Payment'] }
];

export function getStorePreset(id?: StoreId): StorePreset {
	return STORE_PRESETS.find((s) => s.id === id) ?? STORE_PRESETS[STORE_PRESETS.length - 1];
}

export function getStoresForType(type: TxType): StorePreset[] {
	if (type === 'Others') return [];
	const matching = STORE_PRESETS.filter((s) => s.id !== 'other' && s.types.includes(type));
	const otherPreset = STORE_PRESETS[STORE_PRESETS.length - 1];
	return [...matching, otherPreset];
}

export type Transaction = {
    id: string;
    user: string;
    primaryUserId?: string;
    createdBy?: string;
    initials: string;
    avatarBg: string;
    avatarColor: string;
    roleLabel: RoleLabel;
    splitWith?: string[];
    personShares?: PersonBreakdown[];
    payorShare?: number;
    splits?: TransactionSplit[];
    debt_summary?: DebtSummary;
    date: string;
    time: string;
    transactionDateMs?: number;
    type: TxType;
    storeId?: StoreId;
    storeName?: string;
    remarks: string;
    notes?: string;
    evidenceName?: string;
    evidenceFilePath?: string;
    items?: LineItem[];
    currency: CurrencyCode;
    amount: number;
    originalAmount?: number;
    paidAmount?: number;
    allocationsTotal?: number;
    partialPayments?: PartialPayment[];
    sign: 1 | -1;
    status: TxStatus;
};

export type UserOption = {
    name: string;
    initials: string;
    avatarBg: string;
    avatarColor: string;
};

export const availableUsers: UserOption[] = [
    { name: 'You', initials: 'YO', avatarBg: '#dcfce7', avatarColor: '#15803d' },
    { name: 'Miguel', initials: 'MG', avatarBg: '#fef3c7', avatarColor: '#b45309' },
    { name: 'Yssa', initials: 'YS', avatarBg: '#dbeafe', avatarColor: '#2563eb' },
    { name: 'Joan', initials: 'JN', avatarBg: '#fce7f3', avatarColor: '#be185d' }
];

export const currencySymbols: Record<CurrencyCode, string> = {
    PHP: '₱',
    USD: '$',
    EUR: '€'
};

export function getUserMeta(name: string): UserOption {
    if (name === 'You') {
        const active = accountsStore.activeUser;
        const activeLabel = active ? active.display_name.trim() || active.username : '';
        return {
            name: 'You',
            initials: activeLabel ? getInitials(activeLabel) : 'YO',
            avatarBg: '#dcfce7',
            avatarColor: '#15803d'
        };
    }

    const matchedAccount = accountsStore.users.find(
        (u) =>
            u.id === name ||
            (u.display_name.trim() || u.username) === name ||
            u.username === name
    );
    if (matchedAccount) {
        const label = matchedAccount.display_name.trim() || matchedAccount.username;
        return {
            name: label,
            initials: getInitials(label),
            avatarBg: getAvatarColor(matchedAccount.username || label),
            avatarColor: '#1f2d27'
        };
    }

    const legacy = availableUsers.find((u) => u.name === name);
    if (legacy) return legacy;

    return {
        name,
        initials: getInitials(name),
        avatarBg: getAvatarColor(name),
        avatarColor: '#1f2d27'
    };
}

export function formatSignedAmount(amount: number, sign: 1 | -1, code: CurrencyCode = 'PHP'): string {
    const symbol = currencySymbols[code] ?? '₱';
    const formatted = Math.abs(amount).toLocaleString('en-PH', {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2
    });
    return `${sign > 0 ? '+' : '-'}${symbol}${formatted}`;
}

export function formatPlainAmount(amount: number, code: CurrencyCode = 'PHP'): string {
    const symbol = currencySymbols[code] ?? '₱';
    const formatted = Math.abs(amount).toLocaleString('en-PH', {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2
    });
    return `${symbol}${formatted}`;
}

export function toMinorUnits(amount: number): number {
    if (!Number.isFinite(amount)) return 0;
    return Math.round(amount * 100);
}

export function fromMinorUnits(minor: number): number {
    if (!Number.isFinite(minor)) return 0;
    return Number((minor / 100).toFixed(2));
}