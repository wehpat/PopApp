<script lang="ts">
    import { onMount } from 'svelte';
    import { accountsStore, getAvatarColor, getInitials } from '$lib/stores/accounts.svelte';
    import {
        transactionsStore,
        type CreateTransactionInputPayload,
        type CreateTransactionResponse,
        type SplitInputPayload
    } from '$lib/stores/transactions.svelte';
    import StoreLogo from '$lib/components/StoreLogo.svelte';
    import Icon from '$lib/components/Icon.svelte';
    import {
        formatPlainAmount,
        getStorePreset,
        getStoresForType,
        getUserMeta,
        STORE_PRESETS,
        toMinorUnits,
        TX_TYPE_OPTIONS,
        type CurrencyCode,
        type DebtSummary,
        type LineItem,
        type PartialPayment,
        type PartialPaymentMethod,
        type PersonBreakdown,
        type RoleLabel,
        type StoreId,
        type TxStatus,
        type TxType,
        type UserOption
    } from '$lib/types/transaction';

    type Props = {
        oncreate?: (res: CreateTransactionResponse) => void;
    };

    type ModalUserOption = UserOption & {
        accountId?: string;
        username?: string;
        displayLabel: string;
        isYou: boolean;
    };

    type ReviewLine = {
        id: string;
        name: string;
        qty: number;
        unitPrice: number;
        price: number;
        isOthers: boolean;
        group: string[];
        taggedCount: number;
    };

    type FormPartialPayment = {
        id: string;
        user: string;
        method: PartialPaymentMethod;
        amount: string;
        note: string;
    };

    let { oncreate }: Props = $props();

    onMount(() => {
        accountsStore.init();
    });

    let open = $state(false);
    let step = $state<1 | 2>(1);
    let saveStage = $state<'idle' | 'uploading' | 'saving'>('idle');
    let saveError = $state('');
    let isBusy = $derived(saveStage !== 'idle');
    let formUser = $state('You');
    let formRoleLabel = $state<RoleLabel>('Paid by');
    let formSplitUsers = $state<string[]>([]);
    let formType = $state<TxType>('Grocery');
    let formCurrency = $state<CurrencyCode>('PHP');
    let formAmount = $state('');
    let amountSyncedToItems = $state(true);
    let formDate = $state('2026-11-30');
    let formTime = $state('13:36');
    let formStatus = $state<TxStatus>('Settled');
    let formStoreId = $state<StoreId>('sm');
    let showAllStores = $state(false);
    let displayedStores = $derived(showAllStores ? STORE_PRESETS : getStoresForType(formType));
    let formCustomStore = $state('');
    let formRemarks = $state('');
    let formNotes = $state('');

    let isPositiveFlow = $derived(
        formRoleLabel === 'Owes you' ||
            formRoleLabel === 'Income' ||
            formRoleLabel === 'Investment' ||
            formType === 'Income' ||
            formType === 'Investment'
    );

    let storeSectionMeta = $derived.by(() => {
        switch (formType) {
            case 'Income':
                return {
                    label: 'Source / Payer',
                    allLabel: 'All sources',
                    customPlaceholder: 'Enter income source or payer (e.g., Upwork, Bonus)...',
                    remarksPlaceholder: 'Short description (optional, e.g., November payroll or Client milestone)'
                };
            case 'Investment':
                return {
                    label: 'Platform / Fund',
                    allLabel: 'All platforms',
                    customPlaceholder: 'Enter platform or fund name (e.g., COL Financial, Maya)...',
                    remarksPlaceholder: 'Short description (optional, e.g., Monthly MP2 contribution)'
                };
            case 'Bills':
                return {
                    label: 'Biller / Provider',
                    allLabel: 'All billers',
                    customPlaceholder: 'Enter biller or provider name...',
                    remarksPlaceholder: 'Short description (optional, e.g., Monthly Fiber 1699)'
                };
            case 'Subscriptions':
                return {
                    label: 'Service / Platform',
                    allLabel: 'All services',
                    customPlaceholder: 'Enter subscription service name...',
                    remarksPlaceholder: 'Short description (optional, e.g., Monthly family plan)'
                };
            case 'Electronics':
                return {
                    label: 'Store / Merchant / Services',
                    allLabel: 'All stores',
                    customPlaceholder: 'Enter electronics store, merchant or repair (e.g., PCWorks)...',
                    remarksPlaceholder: 'Short description (optional, e.g., USB-C cable, Keyboard, Phone)'
                };
            case 'Transportation':
                return {
                    label: 'Transport / Provider',
                    allLabel: 'All providers',
                    customPlaceholder: 'Enter transport or provider name...',
                    remarksPlaceholder: 'Short description (optional, e.g., Commute to office)'
                };
            case 'Payment':
                return {
                    label: 'Recipient / Channel',
                    allLabel: 'All channels',
                    customPlaceholder: 'Enter recipient or payment channel...',
                    remarksPlaceholder: 'Short description (optional, e.g., Credit card payment)'
                };
            case 'Others':
                return {
                    label: 'Description',
                    allLabel: 'All',
                    customPlaceholder: '',
                    remarksPlaceholder: 'Short description (e.g., Shared dinner, Cash reimbursement)...'
                };
            default:
                return {
                    label: 'Store / Merchant',
                    allLabel: 'All stores',
                    customPlaceholder: 'Enter store or merchant name (e.g., Puregold, Mercury Drug)...',
                    remarksPlaceholder: 'Short description (optional, e.g., Weekly pantry or Dinner)'
                };
        }
    });

    let userFieldLabel = $derived.by(() => {
        switch (formRoleLabel) {
            case 'Paid by':
                return 'Paid By';
            case 'Income':
                return 'Received By';
            case 'Investment':
                return 'Account Holder';
            default:
                return 'User Involved';
        }
    });

    let resolvedStoreName = $derived(
        formType === 'Others'
            ? formRemarks.trim() || 'Others'
            : formStoreId === 'other'
              ? formCustomStore.trim() || 'Other Store'
              : getStorePreset(formStoreId).name
    );

    let previewTransaction = $derived({
        storeId: formStoreId,
        storeName: resolvedStoreName,
        remarks: formRemarks.trim()
    });
    let formEvidenceFile = $state<File | null>(null);
    let evidencePreviewUrl = $state<string | null>(null);
    let showEvidencePreview = $state(false);
    let evidenceInputEl = $state<HTMLInputElement | null>(null);
    let formItems = $state<
        Array<{ id: string; name: string; qty: string; price: string; assignedUsers: string[] }>
    >([]);
    let othersAssignedUsers = $state<string[]>([]);
    let formPartialPayments = $state<FormPartialPayment[]>([]);
    let formError = $state('');

    $effect(() => {
        const file = formEvidenceFile;
        if (!file) {
            evidencePreviewUrl = null;
            showEvidencePreview = false;
            return;
        }

        const url = URL.createObjectURL(file);
        evidencePreviewUrl = url;

        return () => {
            URL.revokeObjectURL(url);
        };
    });

    let activeAccount = $derived(accountsStore.activeUser);
    let activeAccountLabel = $derived(
        activeAccount ? activeAccount.display_name.trim() || activeAccount.username : ''
    );

    let youOption = $derived<ModalUserOption>({
        name: 'You',
        displayLabel: activeAccountLabel ? `You (${activeAccountLabel})` : 'You',
        initials: activeAccountLabel ? getInitials(activeAccountLabel) : 'YO',
        avatarBg: '#dcfce7',
        avatarColor: '#15803d',
        accountId: activeAccount?.id,
        username: activeAccount?.username,
        isYou: true
    });

    let otherAccountOptions = $derived<ModalUserOption[]>(
        accountsStore.users
            .filter((u) => u.id !== activeAccount?.id)
            .map((u) => {
                const name = u.display_name.trim() || u.username;
                return {
                    name,
                    displayLabel: name,
                    initials: getInitials(name),
                    avatarBg: getAvatarColor(u.username || name),
                    avatarColor: '#1f2d27',
                    accountId: u.id,
                    username: u.username,
                    isYou: false
                };
            })
    );

    let modalUsers = $derived<ModalUserOption[]>([youOption, ...otherAccountOptions]);

    let splitEligibleUsers = $derived(modalUsers.filter((u) => u.name !== formUser));

    function resolveUserMeta(name: string): UserOption {
        return modalUsers.find((u) => u.name === name) ?? getUserMeta(name);
    }

    function getItemQty(qtyStr: string): number {
        const parsed = Number.parseInt(qtyStr, 10);
        return Number.isFinite(parsed) && parsed > 0 ? parsed : 1;
    }

    function getItemUnitPrice(priceStr: string): number {
        const parsed = Number.parseFloat(priceStr);
        return Number.isFinite(parsed) && parsed > 0 ? parsed : 0;
    }

    function getItemLineTotal(item: { qty: string; price: string }): number {
        return Number((getItemQty(item.qty) * getItemUnitPrice(item.price)).toFixed(2));
    }

    function getPartialPaymentAmount(amountStr: string): number {
        const parsed = Number.parseFloat(amountStr);
        return Number.isFinite(parsed) && parsed > 0 ? Number(parsed.toFixed(2)) : 0;
    }

    let isSplitMode = $derived(formRoleLabel === 'Paid by' && formUser === 'You');

    // General split participants (payor + users selected in "Users Involved in Payment").
    // Users only tagged on specific items are NOT added here, so they don't get included in "Others" or untagged items.
    let generalParticipants = $derived.by(() => {
        if (formRoleLabel === 'You owe') {
            return formUser ? [formUser] : [];
        }
        if (isSplitMode) {
            return ['You', ...formSplitUsers.filter((u) => u !== 'You')];
        }
        return formUser ? [formUser] : [];
    });

    // Users tagged directly inside the Add Item cards or Others card (even if not pre-selected above)
    let itemTaggedUsers = $derived.by(() => {
        const set = new Set<string>();
        for (const item of formItems) {
            for (const u of item.assignedUsers) {
                if (u && u !== formUser) set.add(u);
            }
        }
        for (const u of othersAssignedUsers) {
            if (u && u !== formUser) set.add(u);
        }
        return Array.from(set);
    });

    let effectiveSplitUsers = $derived.by(() => {
        if (formRoleLabel === 'You owe') return [];
        const base = isSplitMode ? formSplitUsers : [];
        const set = new Set<string>(base);
        for (const u of itemTaggedUsers) {
            if (u !== formUser) set.add(u);
        }
        return Array.from(set);
    });

    let hasSplit = $derived(isSplitMode && effectiveSplitUsers.length > 0);
    let hasOtherUsersInvolved = $derived(
        formRoleLabel !== 'You owe' && effectiveSplitUsers.length > 0
    );

    let allParticipants = $derived.by(() => {
        if (formRoleLabel === 'You owe') {
            return formUser ? [formUser] : [];
        }
        const primary = formUser || 'You';
        return [primary, ...effectiveSplitUsers.filter((u) => u !== primary)];
    });

    let itemTagOptions = $derived.by(() => {
        if (isSplitMode && formSplitUsers.length > 0) {
            return modalUsers.filter((u) => generalParticipants.includes(u.name));
        }
        return modalUsers;
    });

    let itemsSubtotal = $derived(
        Number(formItems.reduce((sum, item) => sum + getItemLineTotal(item), 0).toFixed(2))
    );

    let othersEffectiveGroup = $derived.by(() => {
        if (formRoleLabel === 'You owe') return generalParticipants;
        const valid = othersAssignedUsers.filter((u) => allParticipants.includes(u));
        return valid.length > 0 ? valid : generalParticipants;
    });

    let validPartialPayments = $derived.by<PartialPayment[]>(() => {
        if (!isSplitMode || formSplitUsers.length === 0) return [];
        const entries: PartialPayment[] = [];
        for (const pp of formPartialPayments) {
            if (!formSplitUsers.includes(pp.user)) continue;
            const amount = getPartialPaymentAmount(pp.amount);
            if (amount <= 0) continue;
            entries.push({
                id: pp.id,
                user: pp.user,
                method: pp.method,
                amount,
                note: pp.method === 'Offset' ? pp.note.trim() || undefined : undefined
            });
        }
        return entries;
    });

    let totalPartialPayment = $derived(
        Number(validPartialPayments.reduce((sum, pp) => sum + pp.amount, 0).toFixed(2))
    );

    let partialPaymentByUser = $derived.by<Record<string, number>>(() => {
        const map: Record<string, number> = {};
        for (const pp of validPartialPayments) {
            map[pp.user] = Number(((map[pp.user] ?? 0) + pp.amount).toFixed(2));
        }
        return map;
    });

    /**
     * Shared allocation used by both the live banner (step 1), Add Item debt_summary, and the review page (step 2).
     * - Named items multiply qty × unit price and split among their tagged users (or generalParticipants when untagged).
     * - Anything not covered by an item (or the whole amount when there are no items)
     *   becomes an "Others" line, split evenly among othersAssignedUsers (or generalParticipants).
     */
    let allocation = $derived.by(() => {
        const totalAmount = Number.parseFloat(formAmount);
        if (!totalAmount || totalAmount <= 0) return null;

        const participants = allParticipants;
        if (participants.length === 0) return null;

        const lines: ReviewLine[] = [];
        let itemizedTotal = 0;

        for (const item of formItems) {
            const name = item.name.trim();
            const qty = getItemQty(item.qty);
            const unitPrice = getItemUnitPrice(item.price);
            const lineTotal = Number((qty * unitPrice).toFixed(2));
            if (name === '' || lineTotal <= 0) continue;
            itemizedTotal += lineTotal;

            const validTargets =
                formRoleLabel !== 'You owe'
                    ? item.assignedUsers.filter((u) => participants.includes(u))
                    : [];
            const defaultGroup =
                generalParticipants.length > 0 ? generalParticipants : participants;
            const group = validTargets.length > 0 ? validTargets : defaultGroup;
            lines.push({
                id: item.id,
                name,
                qty,
                unitPrice,
                price: lineTotal,
                isOthers: false,
                group,
                taggedCount: validTargets.length
            });
        }

        const remainder = Number((totalAmount - itemizedTotal).toFixed(2));
        if (remainder > 0.001) {
            const validOthersTargets =
                formRoleLabel !== 'You owe'
                    ? othersAssignedUsers.filter((u) => participants.includes(u))
                    : [];
            const defaultOthersGroup =
                generalParticipants.length > 0 ? generalParticipants : participants;
            const othersGroup =
                validOthersTargets.length > 0 ? validOthersTargets : defaultOthersGroup;
            lines.push({
                id: 'others',
                name: 'Others',
                qty: 1,
                unitPrice: remainder,
                price: remainder,
                isOthers: true,
                group: othersGroup,
                taggedCount: validOthersTargets.length
            });
        }

        const totals: Record<string, number> = Object.fromEntries(participants.map((p) => [p, 0]));
        const perPersonLines: Record<string, Array<{ name: string; qty: number; amount: number; isOthers: boolean }>> =
            Object.fromEntries(participants.map((p) => [p, []]));

        for (const line of lines) {
            const share = line.price / line.group.length;
            for (const person of line.group) {
                totals[person] += share;
                perPersonLines[person].push({
                    name: line.name,
                    qty: line.qty,
                    amount: Number(share.toFixed(2)),
                    isOthers: line.isOthers
                });
            }
        }

        // Round everyone, then push any rounding cents onto the primary user/payor so totals always match.
        const rounded: Record<string, number> = {};
        for (const p of participants) rounded[p] = Number(totals[p].toFixed(2));
        const payor = isSplitMode ? 'You' : formUser;
        const othersSum = participants
            .filter((p) => p !== payor)
            .reduce((s, p) => s + rounded[p], 0);
        if (payor in rounded) {
            rounded[payor] = Number((totalAmount - othersSum).toFixed(2));
        }

        // Build debt_summary keyed by user_id with { name, amount }
        const getUserIdForParticipant = (participantName: string): string => {
            const matched = modalUsers.find((u) => u.name === participantName);
            return matched?.accountId ?? participantName;
        };
        const getDisplayNameForParticipant = (participantName: string): string => {
            if (participantName === 'You') {
                return activeAccountLabel || 'You';
            }
            return participantName;
        };

        const partialByUser: Record<string, number> = {};
        for (const p of participants) {
            if (partialPaymentByUser[p]) {
                partialByUser[p] = partialPaymentByUser[p];
            }
        }
        const totalPartial = totalPartialPayment;
        const netTotalAmount = Number(Math.max(0, totalAmount - totalPartial).toFixed(2));

        const debt_summary: DebtSummary = {};
        if (formRoleLabel === 'Paid by') {
            for (const p of participants) {
                if (p === payor) continue;
                const owedAfterPartial = Math.max(
                    0,
                    Number(((rounded[p] ?? 0) - (partialByUser[p] ?? 0)).toFixed(2))
                );
                debt_summary[getUserIdForParticipant(p)] = {
                    name: getDisplayNameForParticipant(p),
                    amount: owedAfterPartial
                };
            }
        } else if (formRoleLabel === 'Owes you') {
            for (const p of participants) {
                if (p === 'You') continue;
                debt_summary[getUserIdForParticipant(p)] = {
                    name: getDisplayNameForParticipant(p),
                    amount: Math.max(0, Number((rounded[p] ?? 0).toFixed(2)))
                };
            }
        } else if (formRoleLabel === 'You owe') {
            debt_summary[getUserIdForParticipant('You')] = {
                name: getDisplayNameForParticipant('You'),
                amount: Number(totalAmount.toFixed(2))
            };
        }

        const personShares: PersonBreakdown[] = effectiveSplitUsers.map((name) => ({
            user: name,
            amount: Math.max(0, Number(((rounded[name] ?? 0) - (partialByUser[name] ?? 0)).toFixed(2)))
        }));

        const payorShare = Math.max(0, rounded[payor] ?? 0);
        const totalReceivable = Number(personShares.reduce((sum, s) => sum + s.amount, 0).toFixed(2));

        return {
            totalAmount,
            netTotalAmount,
            totalPartial,
            partialByUser,
            validPartialPayments,
            itemizedTotal,
            remainder,
            overAllocated: remainder < -0.001,
            lines,
            participants,
            headcount: participants.length,
            rounded,
            perPersonLines,
            personShares,
            payorShare,
            totalReceivable,
            debt_summary
        };
    });

    let debtSummaryEntries = $derived(Object.entries(allocation?.debt_summary ?? {}));
    let liveSplitBreakdown = $derived(hasSplit && allocation ? allocation : null);

    function getCurrentLocalDate(): string {
        const now = new Date();
        const year = now.getFullYear();
        const month = String(now.getMonth() + 1).padStart(2, '0');
        const day = String(now.getDate()).padStart(2, '0');
        return `${year}-${month}-${day}`;
    }

    function getCurrentLocalTime(): string {
        const now = new Date();
        const hours = String(now.getHours()).padStart(2, '0');
        const minutes = String(now.getMinutes()).padStart(2, '0');
        return `${hours}:${minutes}`;
    }

    function clearEvidenceFile() {
        formEvidenceFile = null;
        showEvidencePreview = false;
        if (evidenceInputEl) {
            evidenceInputEl.value = '';
        }
    }

    function openModal() {
        if (!accountsStore.initialized && !accountsStore.loading) {
            accountsStore.init();
        }
        step = 1;
        formUser = 'You';
        formRoleLabel = 'Paid by';
        formSplitUsers = [];
        formType = 'Grocery';
        formCurrency = 'PHP';
        formAmount = '';
        amountSyncedToItems = true;
        formDate = getCurrentLocalDate();
        formTime = getCurrentLocalTime();
        formStatus = 'Settled';
        formStoreId = 'sm';
        showAllStores = false;
        formCustomStore = '';
        formRemarks = '';
        formNotes = '';
        clearEvidenceFile();
        formItems = [];
        othersAssignedUsers = [];
        formPartialPayments = [];
        formError = '';
        saveStage = 'idle';
        saveError = '';
        open = true;
    }

    function syncStoreForType(newType: TxType) {
        showAllStores = false;
        if (newType === 'Others') {
            formStoreId = 'other';
            formCustomStore = '';
            return;
        }
        const available = getStoresForType(newType);
        const isCurrentValid = available.some((s) => s.id === formStoreId);
        if (!isCurrentValid) {
            formStoreId = available[0]?.id ?? 'other';
        }
    }

    function handleTypeChange(newType: TxType) {
        formType = newType;
        syncStoreForType(newType);
        if (newType === 'Income' || newType === 'Investment') {
            formRoleLabel = newType;
            formUser = 'You';
            formSplitUsers = [];
            othersAssignedUsers = [];
            formPartialPayments = [];
            formItems = formItems.map((it) => ({ ...it, assignedUsers: [] }));
            formStatus = 'Settled';
        } else if (formRoleLabel === 'Income' || formRoleLabel === 'Investment') {
            formRoleLabel = 'Paid by';
            syncPayorStatus();
        }
    }

    function selectStore(id: StoreId) {
        formStoreId = id;
        if (id !== 'other') {
            const preset = getStorePreset(id);
            if (!preset.types.includes(formType)) {
                formType = preset.defaultType;
            }
        }
    }

    function closeModal() {
        if (saveStage !== 'idle') return;
        saveError = '';
        clearEvidenceFile();
        open = false;
    }

    function syncPayorStatus(
        items = formItems,
        splitUsers = formSplitUsers,
        othersUsers = othersAssignedUsers
    ) {
        if (formRoleLabel === 'Paid by' && formUser === 'You') {
            const hasTaggedOther =
                items.some((it) => it.assignedUsers.some((u) => u !== 'You')) ||
                othersUsers.some((u) => u !== 'You');
            formStatus = splitUsers.length > 0 || hasTaggedOther ? 'Unpaid' : 'Settled';
        }
    }

    function handleRoleChange(role: RoleLabel) {
        formRoleLabel = role;
        othersAssignedUsers = [];
        if (role === 'Owes you' || role === 'You owe') {
            formSplitUsers = [];
            formPartialPayments = [];
            formItems = formItems.map((it) => ({ ...it, assignedUsers: [] }));
            if (formUser === 'You') {
                formUser = otherAccountOptions[0]?.name ?? '';
            }
            if (formType === 'Income' || formType === 'Investment') {
                formType = 'Others';
                syncStoreForType('Others');
            }
            formStatus = 'Unpaid';
        } else if (role === 'Income' || role === 'Investment') {
            formUser = 'You';
            formSplitUsers = [];
            formPartialPayments = [];
            formItems = formItems.map((it) => ({ ...it, assignedUsers: [] }));
            if (formType !== role) {
                formType = role;
                syncStoreForType(role);
            }
            formStatus = 'Settled';
        } else {
            formUser = 'You';
            if (formType === 'Income' || formType === 'Investment') {
                formType = 'Grocery';
                syncStoreForType('Grocery');
            }
            formStatus = effectiveSplitUsers.length > 0 ? 'Unpaid' : 'Settled';
        }
    }

    function toggleSplitUser(userName: string) {
        let nextSplitUsers: string[];
        let nextItems = formItems;
        let nextOthers = othersAssignedUsers;

        if (formSplitUsers.includes(userName)) {
            nextSplitUsers = formSplitUsers.filter((name) => name !== userName);
            nextItems = formItems.map((it) => ({
                ...it,
                assignedUsers: it.assignedUsers.filter((u) => u !== userName)
            }));
            nextOthers = othersAssignedUsers.filter((u) => u !== userName);
        } else {
            nextSplitUsers = [...formSplitUsers, userName];
        }

        if (nextSplitUsers.length > 0) {
            const allowed = new Set(['You', ...nextSplitUsers]);
            nextItems = nextItems.map((it) => ({
                ...it,
                assignedUsers: it.assignedUsers.filter((u) => allowed.has(u))
            }));
            nextOthers = nextOthers.filter((u) => allowed.has(u));
        }

        formSplitUsers = nextSplitUsers;
        formItems = nextItems;
        othersAssignedUsers = nextOthers;
        formPartialPayments = formPartialPayments.filter((pp) => nextSplitUsers.includes(pp.user));
        syncPayorStatus(nextItems, nextSplitUsers, nextOthers);
    }

    function toggleItemUserTag(itemId: string, userName: string) {
        const nextItems = formItems.map((item) => {
            if (item.id !== itemId) return item;
            const exists = item.assignedUsers.includes(userName);
            let nextAssigned = exists
                ? item.assignedUsers.filter((u) => u !== userName)
                : [...item.assignedUsers, userName];

            // Collapse to "Everyone" (generalParticipants) when split users are chosen and match generalParticipants
            if (
                formSplitUsers.length > 0 &&
                nextAssigned.length === generalParticipants.length &&
                generalParticipants.every((p) => nextAssigned.includes(p))
            ) {
                nextAssigned = [];
            }
            return { ...item, assignedUsers: nextAssigned };
        });

        formItems = nextItems;
        syncPayorStatus(nextItems, formSplitUsers, othersAssignedUsers);
    }

    function clearItemTags(itemId: string) {
        const nextItems = formItems.map((item) =>
            item.id === itemId ? { ...item, assignedUsers: [] } : item
        );
        formItems = nextItems;
        syncPayorStatus(nextItems, formSplitUsers, othersAssignedUsers);
    }

    function toggleOthersUser(userName: string) {
        const currentGroup =
            othersAssignedUsers.length > 0 ? othersAssignedUsers : generalParticipants;
        const exists = currentGroup.includes(userName);

        let next: string[];
        if (exists) {
            if (currentGroup.length <= 1) return;
            next = currentGroup.filter((u) => u !== userName);
        } else {
            next = [...currentGroup, userName];
        }

        const matchesDefault =
            next.length === generalParticipants.length &&
            generalParticipants.every((p) => next.includes(p));
        const nextOthers = matchesDefault ? [] : next;

        othersAssignedUsers = nextOthers;
        syncPayorStatus(formItems, formSplitUsers, nextOthers);
    }

    function resetOthersUsers() {
        othersAssignedUsers = [];
        syncPayorStatus(formItems, formSplitUsers, []);
    }

    function addFormItem() {
        formItems = [
            ...formItems,
            { id: crypto.randomUUID(), name: '', qty: '1', price: '', assignedUsers: [] }
        ];
    }

    function removeFormItem(id: string) {
        const nextItems = formItems.filter((item) => item.id !== id);
        formItems = nextItems;
        if (amountSyncedToItems && nextItems.length > 0 && itemsSubtotal > 0) {
            formAmount = itemsSubtotal.toFixed(2);
        }
        syncPayorStatus(nextItems, formSplitUsers, othersAssignedUsers);
    }

    function addPartialPayment() {
        if (!isSplitMode || formSplitUsers.length === 0) return;
        const usedUsers = new Set(formPartialPayments.map((pp) => pp.user));
        const defaultUser =
            formSplitUsers.find((u) => !usedUsers.has(u)) ?? formSplitUsers[0];
        formPartialPayments = [
            ...formPartialPayments,
            {
                id: crypto.randomUUID(),
                user: defaultUser,
                method: 'Money',
                amount: '',
                note: ''
            }
        ];
    }

    function removePartialPayment(id: string) {
        formPartialPayments = formPartialPayments.filter((pp) => pp.id !== id);
    }

    function handleItemPriceInput() {
        if (amountSyncedToItems && itemsSubtotal > 0) {
            formAmount = itemsSubtotal.toFixed(2);
        }
    }

    function handleManualAmountInput() {
        amountSyncedToItems = String(formAmount ?? '').trim() === '';
    }

    function syncAmountToItems() {
        if (itemsSubtotal > 0) {
            formAmount = itemsSubtotal.toFixed(2);
            amountSyncedToItems = true;
        }
    }

    function handleEvidenceSelect(event: Event) {
        const input = event.currentTarget as HTMLInputElement;
        formEvidenceFile = input.files?.[0] ?? null;
    }

    function formatDisplayDate(isoDate: string): string {
        const parsed = new Date(`${isoDate}T00:00:00`);
        if (Number.isNaN(parsed.getTime())) return isoDate;
        return parsed.toLocaleDateString('en-US', {
            month: 'short',
            day: 'numeric',
            year: 'numeric'
        });
    }

    function formatDisplayTime(time24: string): string {
        const [rawHour, rawMinute] = time24.split(':');
        const hour = Number.parseInt(rawHour ?? '', 10);
        const minute = Number.parseInt(rawMinute ?? '', 10);
        if (Number.isNaN(hour) || Number.isNaN(minute)) return time24;

        const period = hour >= 12 ? 'PM' : 'AM';
        const hour12 = hour % 12 === 0 ? 12 : hour % 12;
        return `${hour12}:${String(minute).padStart(2, '0')} ${period}`;
    }

    /** Step 1 → Step 2: validate, then show the review page. */
    function handleGoToReview(event: SubmitEvent) {
        event.preventDefault();
        const requiresOtherUser = formRoleLabel === 'Owes you' || formRoleLabel === 'You owe';
        if (requiresOtherUser && !formUser) {
            formError = 'Please add another user in Manage Accounts before recording this role.';
            return;
        }
        if (!formUser) {
            formError = 'Please select a user for this transaction.';
            return;
        }
        const numericAmount = Number.parseFloat(formAmount);
        if (!numericAmount || numericAmount <= 0) {
            formError = 'Please enter a valid amount greater than 0.';
            return;
        }
        if (formType !== 'Others' && formStoreId === 'other' && !formCustomStore.trim()) {
            formError = `Please enter a ${storeSectionMeta.label.toLowerCase()} name.`;
            return;
        }
        if (allocation?.overAllocated) {
            formError = `Items total (${formatPlainAmount(allocation.itemizedTotal, formCurrency)}) is more than the amount. Adjust the amount or the item prices.`;
            return;
        }
        if (isSplitMode && formSplitUsers.length > 0) {
            const missingOffsetNote = formPartialPayments.find(
                (pp) =>
                    formSplitUsers.includes(pp.user) &&
                    pp.method === 'Offset' &&
                    getPartialPaymentAmount(pp.amount) > 0 &&
                    !pp.note.trim()
            );
            if (missingOffsetNote) {
                formError = `Please specify what ${missingOffsetNote.user}'s offset was for (e.g., Paid for my transportation).`;
                return;
            }
            if (totalPartialPayment > numericAmount) {
                formError = `Partial payments (${formatPlainAmount(totalPartialPayment, formCurrency)}) cannot exceed the total amount (${formatPlainAmount(numericAmount, formCurrency)}).`;
                return;
            }
        }
        formError = '';
        step = 2;
        scrollModalToTop();
    }

    function goBackToEdit() {
        if (isBusy) return;
        saveError = '';
        step = 1;
        scrollModalToTop();
    }

    let modalEl = $state<HTMLDivElement | null>(null);
    function scrollModalToTop() {
        queueMicrotask(() => modalEl?.scrollTo({ top: 0, behavior: 'smooth' }));
    }

    function computeTransactionDateMs(ymd: string, hm: string): number {
        const [year, month, day] = ymd.split('-').map(Number);
        const [hour, minute] = hm.split(':').map(Number);
        if (!year || !month || !day) return Date.now();
        return new Date(
            year,
            month - 1,
            day,
            Number.isFinite(hour) ? hour : 0,
            Number.isFinite(minute) ? minute : 0,
            0,
            0
        ).getTime();
    }

    /** Step 2: upload-first evidence transfer followed by atomic SQLite save. */
    async function handleSaveTransaction() {
        if (!allocation) {
            step = 1;
            return;
        }
        if (isBusy) return;

        saveError = '';

        const savedItems: LineItem[] = allocation.lines.map((line) => {
            const source = formItems.find((it) => it.id === line.id);
            const assigned = line.isOthers
                ? line.group.length < allocation.participants.length
                    ? [...line.group]
                    : []
                : source && source.assignedUsers.length > 0
                  ? [...source.assignedUsers]
                  : line.group.length < allocation.participants.length
                    ? [...line.group]
                    : [];
            return {
                id: line.isOthers ? crypto.randomUUID() : line.id,
                name: line.name,
                qty: line.qty,
                price: toMinorUnits(line.price),
                assignedUsers: assigned
            };
        });

        const debtSummaryMinor: Record<string, { name: string; amount: number }> = {};
        for (const [key, entry] of Object.entries(allocation.debt_summary)) {
            debtSummaryMinor[key] = {
                name: entry.name,
                amount: toMinorUnits(entry.amount)
            };
        }

        const partialPaymentsMinor = allocation.validPartialPayments.map((pp) => ({
            id: pp.id,
            user: pp.user,
            method: pp.method,
            amount: toMinorUnits(pp.amount),
            note: pp.note
        }));

        const primaryOption = modalUsers.find((u) => u.name === formUser);
        const primaryUserId =
            primaryOption?.accountId ??
            (formUser === 'You' ? (activeAccount?.id ?? 'You') : formUser);
        const primaryUserName = primaryOption?.name ?? formUser;
        const createdBy = activeAccount?.id ?? 'You';

        const splitsPayload: SplitInputPayload[] = hasSplit
            ? effectiveSplitUsers.map((participantName) => {
                  const matched = modalUsers.find((u) => u.name === participantName);
                  const owedMinor = toMinorUnits(allocation.rounded[participantName] ?? 0);
                  const rawPaidMinor = toMinorUnits(allocation.partialByUser[participantName] ?? 0);
                  const paidMinor = Math.min(owedMinor, Math.max(0, rawPaidMinor));
                  return {
                      user_id: matched?.accountId ?? participantName,
                      user_name: participantName,
                      owed_amount: owedMinor,
                      paid_amount: paidMinor
                  };
              })
            : [];

        const derivedSign: 1 | -1 = isPositiveFlow ? 1 : -1;
        const payload: CreateTransactionInputPayload = {
            amount: toMinorUnits(allocation.netTotalAmount),
            original_amount:
                allocation.totalPartial > 0 ? toMinorUnits(allocation.totalAmount) : null,
            currency: formCurrency,
            sign: derivedSign,
            payor_share: hasSplit ? toMinorUnits(allocation.payorShare) : 0,
            role_label: formRoleLabel,
            primary_user_id: primaryUserId,
            primary_user_name: primaryUserName,
            created_by: createdBy,
            transaction_type: formType,
            transaction_status: formStatus,
            store_id: formType === 'Others' ? null : formStoreId,
            store_name: formType === 'Others' ? null : resolvedStoreName,
            remarks: formRemarks.trim(),
            notes: formNotes.trim() || null,
            items: savedItems.length > 0 ? savedItems : null,
            debt_summary: Object.keys(debtSummaryMinor).length > 0 ? debtSummaryMinor : null,
            partial_payments: partialPaymentsMinor.length > 0 ? partialPaymentsMinor : null,
            splits: splitsPayload,
            transaction_date_ymd: formDate,
            transaction_date: computeTransactionDateMs(formDate, formTime)
        };

        try {
            const response = await transactionsStore.createTransaction(payload, {
                evidenceFile: formEvidenceFile,
                onStageChange: (stage) => {
                    saveStage = stage;
                }
            });
            saveStage = 'idle';
            oncreate?.(response);
            closeModal();
        } catch (err) {
            saveStage = 'idle';
            saveError = err instanceof Error ? err.message : String(err);
        }
    }

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === 'Escape') {
            if (showEvidencePreview) {
                showEvidencePreview = false;
            } else if (open) {
                closeModal();
            }
            return;
        }

        if (!open || step !== 1 || showEvidencePreview) return;
        if (!event.altKey || event.ctrlKey || event.metaKey) return;

        const key = event.key.toLowerCase();
        if (key === 'a') {
            event.preventDefault();
            addFormItem();
        } else if (key === 'p' && isSplitMode && formSplitUsers.length > 0) {
            event.preventDefault();
            addPartialPayment();
        }
    }
</script>

<svelte:window onkeydown={handleKeydown} />

{#snippet icon(name: 'plus' | 'close' | 'paperclip' | 'users' | 'trash' | 'back' | 'check' | 'eye', size = 18)}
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
        {#if name === 'plus'}
            <path d="M12 5v14M5 12h14" />
        {:else if name === 'close'}
            <path d="M18 6 6 18M6 6l12 12" />
        {:else if name === 'back'}
            <path d="m15 18-6-6 6-6" />
        {:else if name === 'check'}
            <path d="M20 6 9 17l-5-5" />
        {:else if name === 'eye'}
            <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7-10-7-10-7Z" />
            <circle cx="12" cy="12" r="3" />
        {:else if name === 'paperclip'}
            <path d="m21.44 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48" />
        {:else if name === 'users'}
            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
            <circle cx="9" cy="7" r="4" />
            <path d="M22 21v-2a4 4 0 0 0-3-3.87" />
            <path d="M16 3.13a4 4 0 0 1 0 7.75" />
        {:else if name === 'trash'}
            <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
        {/if}
    </svg>
{/snippet}

<button type="button" class="tx-add-btn" onclick={openModal}>
    {@render icon('plus', 15)}
    <span>Add Transaction</span>
</button>

{#if open}
    <div
            class="tx-modal-backdrop"
            role="presentation"
    >
        <div
                class="tx-modal"
                role="dialog"
                aria-modal="true"
                aria-labelledby="tx-add-title"
                bind:this={modalEl}
        >
            <div class="tx-modal-top">
                <div class="tx-modal-id-group">
                    <div class="tx-modal-icon">
                        {@render icon(step === 1 ? 'plus' : 'check', 18)}
                    </div>
                    <div>
                        <p class="tx-modal-kicker">
                            {step === 1 ? 'New Ledger Entry' : 'Review Before Saving'}
                        </p>
                        <h2 id="tx-add-title" class="tx-modal-title">
                            {step === 1 ? 'Add Transaction' : 'Split & Breakdown'}
                        </h2>
                    </div>
                </div>
                <button
                        type="button"
                        class="tx-modal-close"
                        aria-label="Close add transaction form"
                        disabled={isBusy}
                        onclick={closeModal}
                >
                    {@render icon('close', 16)}
                </button>
            </div>

            <!-- Step indicator -->
            <div class="tx-steps" aria-label="Progress">
                <div class="tx-step" class:active={step === 1} class:done={step === 2}>
                    <span class="tx-step-dot">{step === 2 ? '✓' : '1'}</span>
                    <span>Details</span>
                </div>
                <div class="tx-step-line" class:done={step === 2}></div>
                <div class="tx-step" class:active={step === 2}>
                    <span class="tx-step-dot">2</span>
                    <span>Review</span>
                </div>
            </div>

            {#if step === 1}
                <form class="tx-form" onsubmit={handleGoToReview}>
                    {#if formError}
                        <p class="tx-form-error">{formError}</p>
                    {/if}

                    <!-- Section 1: Amount & Schedule -->
                    <div class="tx-form-section">
                        <div class="tx-field">
                            <div class="tx-label-row">
                                <label for="tx-amount-input" class="tx-modal-label">Amount</label>
                                <span class="tx-flow-badge" class:positive={isPositiveFlow}>
                                    {isPositiveFlow ? '+ Positive (Inflow)' : '− Expense / Outflow'}
                                </span>
                            </div>
                            <div class="tx-amount-box">
                                <select bind:value={formCurrency} aria-label="Currency" class="tx-currency-select">
                                    <option value="PHP">₱ PHP</option>
                                    <option value="USD">$ USD</option>
                                    <option value="EUR">€ EUR</option>
                                </select>
                                <input
                                        id="tx-amount-input"
                                        type="number"
                                        step="0.01"
                                        min="0.01"
                                        placeholder="0.00"
                                        bind:value={formAmount}
                                        oninput={handleManualAmountInput}
                                        class="tx-input plain"
                                        required
                                />
                            </div>

                            {#if liveSplitBreakdown}
                                <div class="tx-split-banner">
                                    <div class="tx-split-banner-header">
                                        <div class="tx-split-banner-main">
                                            {@render icon('users', 14)}
                                            <span>
												Split across <strong>{liveSplitBreakdown.headcount}</strong> · Your share:
												<strong>{formatPlainAmount(liveSplitBreakdown.payorShare, formCurrency)}</strong>
											</span>
                                        </div>
                                        <span class="tx-split-banner-sub">
											Owed to you: {formatPlainAmount(liveSplitBreakdown.totalReceivable, formCurrency)}
										</span>
                                    </div>

                                    <div class="tx-split-pills">
                                        {#each liveSplitBreakdown.personShares as share (share.user)}
											<span class="tx-share-pill">
												{share.user} owes <strong>{formatPlainAmount(share.amount, formCurrency)}</strong>
											</span>
                                        {/each}
                                    </div>
                                </div>
                            {/if}
                        </div>

                        <!-- Date & Time -->
                        <div class="tx-form-row two-col">
                            <div class="tx-field">
                                <div class="tx-label-row">
                                    <label for="tx-date-input" class="tx-modal-label">Date</label>
                                </div>
                                <input
                                        id="tx-date-input"
                                        type="date"
                                        bind:value={formDate}
                                        class="tx-input"
                                        required
                                />
                            </div>

                            <div class="tx-field">
                                <div class="tx-label-row">
                                    <label for="tx-time-input" class="tx-modal-label">Time</label>
                                    <span class="tx-time-preview">{formatDisplayTime(formTime)}</span>
                                </div>
                                <input
                                        id="tx-time-input"
                                        type="time"
                                        bind:value={formTime}
                                        class="tx-input"
                                        required
                                />
                            </div>
                        </div>
                    </div>

                    <!-- Section 2: Balance Role & People -->
                    <div class="tx-form-section">
                        <div class="tx-form-row two-col">
                            <div class="tx-field">
                                <label for="tx-role-select" class="tx-modal-label">Balance Role</label>
                                <select
                                        id="tx-role-select"
                                        bind:value={formRoleLabel}
                                        onchange={(e) =>
										handleRoleChange((e.currentTarget as HTMLSelectElement).value as RoleLabel)}
                                        class="tx-input"
                                >
                                    <option value="Paid by">Paid by (− Expense / Split)</option>
                                    <option value="Owes you">Owes you (+ Receivable)</option>
                                    <option value="You owe">You owe (− Payable)</option>
                                    <option value="Income">Income (+ Inflow)</option>
                                    <option value="Investment">Investment (+ Asset / Gain)</option>
                                </select>
                            </div>

                            <div class="tx-field">
                                <label for="tx-user-select" class="tx-modal-label">{userFieldLabel}</label>
                                <select
                                        id="tx-user-select"
                                        bind:value={formUser}
                                        onchange={() => {
										formSplitUsers = formSplitUsers.filter((u) => u !== formUser);
										formPartialPayments = formPartialPayments.filter((pp) =>
											formSplitUsers.includes(pp.user)
										);
									}}
                                        class="tx-input"
                                >
                                    {#if formRoleLabel === 'Paid by' || formRoleLabel === 'Income' || formRoleLabel === 'Investment'}
                                        {#each modalUsers as u (u.name)}
                                            <option value={u.name}>{u.displayLabel}</option>
                                        {/each}
                                    {:else if otherAccountOptions.length > 0}
                                        {#each otherAccountOptions as u (u.name)}
                                            <option value={u.name}>{u.displayLabel}</option>
                                        {/each}
                                    {:else}
                                        <option value="" disabled>No other users in accounts</option>
                                    {/if}
                                </select>
                            </div>
                        </div>

                        <!-- Users Involved in Payment (Shown when Paid by You) -->
                        {#if isSplitMode}
                            <div class="tx-field">
                                <div class="tx-label-row">
                                    <span class="tx-modal-label">Split With (Optional)</span>
                                    <span class="tx-split-hint">
										{effectiveSplitUsers.length > 0
                                            ? `${effectiveSplitUsers.length + 1} people (incl. You)`
                                            : 'Personal (no split)'}
									</span>
                                </div>
                                {#if splitEligibleUsers.length > 0}
                                    <div class="tx-chip-group">
                                        {#each splitEligibleUsers as u (u.name)}
                                            {@const selected = formSplitUsers.includes(u.name)}
                                            <button
                                                    type="button"
                                                    class="tx-user-chip"
                                                    class:selected
                                                    onclick={() => toggleSplitUser(u.name)}
                                            >
												<span
                                                        class="tx-chip-avatar"
                                                        style="background-color: {u.avatarBg}; color: {u.avatarColor};"
                                                >
													{u.initials}
												</span>
                                                <span>{u.displayLabel}</span>
                                                {#if selected}
                                                    <span class="tx-chip-check">✓</span>
                                                {/if}
                                            </button>
                                        {/each}
                                    </div>
                                {:else}
                                    <p class="tx-no-users-hint">
                                        No other user accounts yet. Add users in Manage Accounts to split payments.
                                    </p>
                                {/if}
                            </div>
                        {/if}
                    </div>

                    <!-- Section 3: Transaction Type, Source/Store & Description -->
                    <div class="tx-form-section">
                        <div class="tx-field">
                            <div class="tx-label-row">
                                <span class="tx-modal-label">Transaction Type</span>
                                <div class="tx-type-status-inline">
                                    <label for="tx-status-select" class="tx-status-label">Status</label>
                                    <select id="tx-status-select" bind:value={formStatus} class="tx-status-select">
                                        <option value="Settled">Settled</option>
                                        <option value="Unpaid">Unpaid</option>
                                        <option value="Partial">Partial</option>
                                    </select>
                                </div>
                            </div>

                            <div class="tx-type-pills">
                                {#each TX_TYPE_OPTIONS as opt (opt.id)}
                                    <button
                                        type="button"
                                        class="tx-type-pill"
                                        class:active={formType === opt.id}
                                        onclick={() => handleTypeChange(opt.id)}
                                    >
                                        <Icon name={opt.icon} size={14} />
                                        <span>{opt.label}</span>
                                    </button>
                                {/each}
                            </div>
                        </div>

                        <!-- Context-aware Store / Source / Platform & Short Description -->
                        <div class="tx-field">
                            {#if formType !== 'Others'}
                                <div class="tx-label-row">
                                    <div class="tx-label-with-count">
                                        <span class="tx-modal-label">{storeSectionMeta.label}</span>
                                        <span class="tx-store-count-badge">
                                            {showAllStores ? storeSectionMeta.allLabel : formType} ({displayedStores.length})
                                        </span>
                                    </div>
                                    <div class="tx-store-header-actions">
                                        <span class="tx-split-hint">{getStorePreset(formStoreId).category}</span>
                                        <button
                                            type="button"
                                            class="tx-toggle-stores-btn"
                                            class:active={showAllStores}
                                            onclick={() => (showAllStores = !showAllStores)}
                                        >
                                            {showAllStores ? `${formType} only` : 'Show all'}
                                        </button>
                                    </div>
                                </div>

                                <div class="tx-store-grid">
                                    {#each displayedStores as store (store.id)}
                                        <button
                                            type="button"
                                            class="tx-store-tile"
                                            class:active={formStoreId === store.id}
                                            onclick={() => selectStore(store.id)}
                                            title={`${store.name} · ${store.category}`}
                                        >
                                            <StoreLogo size={28} storeId={store.id} />
                                            <span class="tx-store-tile-name">{store.name}</span>
                                            {#if store.category === 'Membership Shopping'}
                                                <span class="tx-store-tile-badge">Club</span>
                                            {/if}
                                        </button>
                                    {/each}
                                </div>

                                {#if formStoreId === 'other'}
                                    <input
                                        type="text"
                                        placeholder={storeSectionMeta.customPlaceholder}
                                        bind:value={formCustomStore}
                                        class="tx-input mt-2"
                                        required
                                    />
                                {/if}
                            {:else}
                                <label for="tx-remarks-input" class="tx-modal-label">Description</label>
                            {/if}

                            <input
                                id="tx-remarks-input"
                                type="text"
                                placeholder={storeSectionMeta.remarksPlaceholder}
                                bind:value={formRemarks}
                                class="tx-input"
                                class:mt-2={formType !== 'Others'}
                            />
                        </div>
                    </div>

                    <!-- Dynamic Line Items Builder with Multi-User Tagging -->
                    <div class="tx-field">
                        <div class="tx-label-row">
                            <span class="tx-modal-label">Transaction Items (Optional)</span>
                            <button type="button" class="tx-inline-add-btn" onclick={addFormItem} title="Shortcut: Alt + A">
                                {@render icon('plus', 13)}
                                <span>Add Item</span>
                            </button>
                        </div>

                        {#if formItems.length > 0}
                            <div class="tx-dynamic-items">
                                {#each formItems as item, idx (item.id)}
                                    {@const itemQtyNum = getItemQty(item.qty)}
                                    {@const itemUnitPriceNum = getItemUnitPrice(item.price)}
                                    {@const itemLineTotal = getItemLineTotal(item)}
                                    {@const itemDivisor =
                                        item.assignedUsers.length > 0
                                            ? item.assignedUsers.length
                                            : Math.max(1, generalParticipants.length)}
                                    <div class="tx-dynamic-item-card">
                                        <div class="tx-dynamic-row">
                                            <input
                                                    type="text"
                                                    placeholder={`Item #${idx + 1} name`}
                                                    bind:value={item.name}
                                                    class="tx-input item-name"
                                            />
                                            <input
                                                    type="number"
                                                    min="1"
                                                    placeholder="Qty"
                                                    aria-label="Quantity"
                                                    bind:value={item.qty}
                                                    oninput={handleItemPriceInput}
                                                    class="tx-input item-qty"
                                            />
                                            <input
                                                    type="number"
                                                    step="0.01"
                                                    min="0"
                                                    placeholder="Unit price"
                                                    aria-label="Unit price"
                                                    bind:value={item.price}
                                                    oninput={handleItemPriceInput}
                                                    class="tx-input item-price"
                                            />
                                            <button
                                                    type="button"
                                                    class="tx-item-remove"
                                                    aria-label="Remove item"
                                                    onclick={() => removeFormItem(item.id)}
                                            >
                                                {@render icon('trash', 14)}
                                            </button>
                                        </div>

                                        {#if itemQtyNum > 1 && itemUnitPriceNum > 0}
                                            <div class="tx-item-line-total">
                                                <span>{itemQtyNum} × {formatPlainAmount(itemUnitPriceNum, formCurrency)}</span>
                                                <strong>= {formatPlainAmount(itemLineTotal, formCurrency)}</strong>
                                            </div>
                                        {/if}

                                        {#if otherAccountOptions.length > 0 && formRoleLabel !== 'You owe'}
                                            <div class="tx-item-tags-section">
                                                <div class="tx-item-tags-header">
													<span class="tx-item-assign-label">
														{#if item.assignedUsers.length === 0}
                                                            {#if generalParticipants.length > 1}
                                                                Split evenly across {generalParticipants.join(', ')}
                                                            {:else}
                                                                Assigned to {formUser === 'You' ? youOption.displayLabel : formUser} · Tag users to split
                                                            {/if}
														{:else}
															Tagged ({item.assignedUsers.length}):
                                                            {itemLineTotal > 0
                                                                ? `${formatPlainAmount(itemLineTotal / itemDivisor, formCurrency)} each`
                                                                : 'Split among tagged'}
														{/if}
													</span>

                                                    {#if item.assignedUsers.length > 0}
                                                        <button
                                                                type="button"
                                                                class="tx-reset-tags-btn"
                                                                onclick={() => clearItemTags(item.id)}
                                                        >
                                                            {generalParticipants.length > 1 ? 'Reset to General' : 'Clear Tags'}
                                                        </button>
                                                    {/if}
                                                </div>

                                                <div class="tx-mini-tag-list">
                                                    {#each itemTagOptions as personOpt (personOpt.name)}
                                                        {@const isTagged = item.assignedUsers.includes(personOpt.name)}
                                                        <button
                                                                type="button"
                                                                class="tx-mini-tag"
                                                                class:active={isTagged}
                                                                onclick={() => toggleItemUserTag(item.id, personOpt.name)}
                                                        >
															<span
                                                                    class="tx-mini-dot"
                                                                    style="background-color: {personOpt.avatarBg};"
                                                            ></span>
                                                            <span>{personOpt.name}</span>
                                                        </button>
                                                    {/each}
                                                </div>
                                            </div>
                                        {/if}
                                    </div>
                                {/each}

                                {#if allocation && allocation.remainder > 0.001 && otherAccountOptions.length > 0 && formRoleLabel !== 'You owe'}
                                    <div class="tx-dynamic-item-card others-card">
                                        <div class="tx-item-tags-header">
                                            <span class="tx-others-title">
                                                Others (Remaining)
                                                <strong>{formatPlainAmount(allocation.remainder, formCurrency)}</strong>
                                            </span>
                                            {#if othersAssignedUsers.length > 0}
                                                <button
                                                        type="button"
                                                        class="tx-reset-tags-btn"
                                                        onclick={resetOthersUsers}
                                                >
                                                    Reset
                                                </button>
                                            {/if}
                                        </div>

                                        <span class="tx-item-assign-label">
                                            {#if othersEffectiveGroup.length > 1}
                                                Split evenly across {othersEffectiveGroup.join(', ')} · {formatPlainAmount(
                                                    allocation.remainder / othersEffectiveGroup.length,
                                                    formCurrency
                                                )} each
                                            {:else}
                                                Assigned to {othersEffectiveGroup[0] ?? formUser} only · Tag users to split remaining items
                                            {/if}
                                        </span>

                                        <div class="tx-mini-tag-list">
                                            {#each itemTagOptions as personOpt (personOpt.name)}
                                                {@const inOthers = othersEffectiveGroup.includes(personOpt.name)}
                                                <button
                                                        type="button"
                                                        class="tx-mini-tag others-pill"
                                                        class:active={inOthers}
                                                        onclick={() => toggleOthersUser(personOpt.name)}
                                                >
                                                    <span
                                                            class="tx-mini-dot"
                                                            style="background-color: {personOpt.avatarBg};"
                                                    ></span>
                                                    <span>{personOpt.name}</span>
                                                </button>
                                            {/each}
                                        </div>
                                    </div>
                                {/if}

                                <div class="tx-items-subtotal-bar">
									<span>
										Items total: <strong>{formatPlainAmount(itemsSubtotal, formCurrency)}</strong>
									</span>
                                    {#if !amountSyncedToItems && itemsSubtotal > 0 && Math.abs((Number.parseFloat(formAmount) || 0) - itemsSubtotal) > 0.001}
                                        <button
                                                type="button"
                                                class="tx-reset-tags-btn"
                                                onclick={syncAmountToItems}
                                        >
                                            Use items total
                                        </button>
                                    {:else}
                                        <span class="tx-items-hint">
											{generalParticipants.length > 1
                                                ? 'Item-only users excluded from Others'
                                                : 'Auto-updates Amount'}
										</span>
                                    {/if}
                                </div>

                                {#if debtSummaryEntries.length > 0 && (hasOtherUsersInvolved || formRoleLabel !== 'Paid by')}
                                    <div class="tx-debt-summary-box">
                                        <div class="tx-debt-summary-head">
                                            <span class="tx-debt-summary-title">Debt Summary</span>
                                            <span class="tx-debt-summary-sub">
                                                {debtSummaryEntries.length} {debtSummaryEntries.length === 1 ? 'user' : 'users'}
                                            </span>
                                        </div>
                                        <div class="tx-debt-summary-list">
                                            {#each debtSummaryEntries as [debtorId, entry] (debtorId)}
                                                {@const isYouDebtor = debtorId === (youOption.accountId ?? 'You')}
                                                {@const meta = resolveUserMeta(isYouDebtor ? 'You' : entry.name)}
                                                <div class="tx-debt-summary-pill">
                                                    <span
                                                            class="tx-mini-dot"
                                                            style="background-color: {meta.avatarBg};"
                                                    ></span>
                                                    <span>
                                                        {isYouDebtor ? 'You owe' : `${entry.name} owes`}
                                                        <strong>{formatPlainAmount(entry.amount, formCurrency)}</strong>
                                                    </span>
                                                </div>
                                            {/each}
                                        </div>
                                    </div>
                                {/if}
                            </div>
                        {:else}
                            <p class="tx-others-hint">
                                No items added — the whole amount will be recorded as <strong>Others</strong>.
                            </p>
                        {/if}
                    </div>

                    <!-- Partial Payments (Only when Split With users are selected) -->
                    {#if isSplitMode && formSplitUsers.length > 0}
                        <div class="tx-field">
                            <div class="tx-label-row">
                                <span class="tx-modal-label">Partial Payments (Optional)</span>
                                <button type="button" class="tx-inline-add-btn" onclick={addPartialPayment} title="Shortcut: Alt + P">
                                    {@render icon('plus', 13)}
                                    <span>Add Partial Payment</span>
                                </button>
                            </div>

                            {#if formPartialPayments.length > 0}
                                <div class="tx-dynamic-items">
                                    {#each formPartialPayments as pp (pp.id)}
                                        <div class="tx-dynamic-item-card tx-partial-card">
                                            <div class="tx-partial-row">
                                                <select
                                                        aria-label="Partial payment user"
                                                        bind:value={pp.user}
                                                        class="tx-input tx-partial-user"
                                                >
                                                    {#each formSplitUsers as splitUser (splitUser)}
                                                        <option value={splitUser}>{splitUser}</option>
                                                    {/each}
                                                </select>

                                                <div class="tx-partial-method-toggle" role="group" aria-label="Partial payment type">
                                                    <button
                                                            type="button"
                                                            class="tx-method-pill"
                                                            class:active={pp.method === 'Money'}
                                                            onclick={() => (pp.method = 'Money')}
                                                    >
                                                        Money
                                                    </button>
                                                    <button
                                                            type="button"
                                                            class="tx-method-pill"
                                                            class:active={pp.method === 'Offset'}
                                                            onclick={() => (pp.method = 'Offset')}
                                                    >
                                                        Offset
                                                    </button>
                                                </div>

                                                <input
                                                        type="number"
                                                        step="0.01"
                                                        min="0"
                                                        placeholder="Amount"
                                                        aria-label="Partial payment amount"
                                                        bind:value={pp.amount}
                                                        class="tx-input tx-partial-amount"
                                                />

                                                <button
                                                        type="button"
                                                        class="tx-item-remove"
                                                        aria-label="Remove partial payment"
                                                        onclick={() => removePartialPayment(pp.id)}
                                                >
                                                    {@render icon('trash', 14)}
                                                </button>
                                            </div>

                                            {#if pp.method === 'Offset'}
                                                <input
                                                        type="text"
                                                        placeholder={`Specify offset for ${pp.user} (e.g., Paid for my transportation)`}
                                                        aria-label="Offset details"
                                                        bind:value={pp.note}
                                                        class="tx-input tx-partial-note"
                                                />
                                            {/if}
                                        </div>
                                    {/each}

                                    {#if totalPartialPayment > 0}
                                        <div class="tx-items-subtotal-bar">
                                            <span>
                                                Partial payments: <strong>−{formatPlainAmount(totalPartialPayment, formCurrency)}</strong>
                                            </span>
                                            {#if Number.parseFloat(formAmount) > 0}
                                                <span class="tx-items-hint">
                                                    Net total: <strong>{formatPlainAmount(Math.max(0, Number.parseFloat(formAmount) - totalPartialPayment), formCurrency)}</strong>
                                                </span>
                                            {/if}
                                        </div>
                                    {/if}
                                </div>
                            {:else}
                                <p class="tx-others-hint">
                                    Deduct money paid upfront or an offset (e.g., someone paid for your transportation) from the total amount.
                                </p>
                            {/if}
                        </div>
                    {/if}

                    <!-- Optional Detailed Notes -->
                    <div class="tx-field">
                        <label for="tx-notes-input" class="tx-modal-label">Notes (Optional)</label>
                        <textarea
                                id="tx-notes-input"
                                rows="2"
                                placeholder="Additional context, payment method, or split explanation..."
                                bind:value={formNotes}
                                class="tx-textarea"
                        ></textarea>
                    </div>

                    <!-- Evidence / Proof File Attachment -->
                    <div class="tx-field">
                        <label for="tx-evidence-input" class="tx-modal-label">
                            Evidence / Proof (Receipt or Screenshot)
                        </label>
                        <label class="tx-file-drop" for="tx-evidence-input">
                            <span class="tx-file-icon">{@render icon('paperclip', 16)}</span>
                            <span class="tx-file-copy">
                                {#if formEvidenceFile}
                                    <strong>{formEvidenceFile.name}</strong>
                                    <span>{(formEvidenceFile.size / 1024).toFixed(1)} KB · Saved to local app storage</span>
                                {:else}
                                    <strong>Attach receipt image or PDF</strong>
                                    <span>PNG, JPG, WEBP, or PDF stored in your configured local folder</span>
                                {/if}
                            </span>
                            {#if formEvidenceFile}
                                <button
                                        type="button"
                                        class="tx-file-clear"
                                        onclick={(e) => {
										e.preventDefault();
										clearEvidenceFile();
									}}
                                >
                                    Remove
                                </button>
                            {/if}
                        </label>
                        <input
                                id="tx-evidence-input"
                                bind:this={evidenceInputEl}
                                type="file"
                                accept="image/*,.pdf"
                                onchange={handleEvidenceSelect}
                                class="sr-only"
                        />
                    </div>

                    <div class="tx-modal-actions">
                        <button type="button" class="tx-modal-cancel" onclick={closeModal}>Cancel</button>
                        <button type="submit" class="tx-modal-done">Review Split →</button>
                    </div>
                </form>
            {:else if allocation}
                <!-- ============ STEP 2: REVIEW ============ -->
                <div class="tx-review">
                    <!-- Summary -->
                    <div class="tx-review-summary">
                        <div class="tx-review-summary-top">
                            <div>
                                <p class="tx-modal-label">Total Amount</p>
                                <p class="tx-review-total" class:positive={isPositiveFlow}>
                                    {isPositiveFlow ? '+' : ''}{formatPlainAmount(allocation.netTotalAmount, formCurrency)}
                                </p>
                                {#if allocation.totalPartial > 0}
                                    <p class="tx-review-desc">
                                        Original {formatPlainAmount(allocation.totalAmount, formCurrency)} − Partial {formatPlainAmount(allocation.totalPartial, formCurrency)}
                                    </p>
                                {/if}
                            </div>
                            <span
                                class="tx-status-badge"
                                class:unpaid={formStatus === 'Unpaid'}
                                class:partial={formStatus === 'Partial'}
                            >{formStatus}</span>
                        </div>
                        <div class="tx-review-store">
                            <StoreLogo storeId={previewTransaction.storeId} size={32} />
                            <div>
                                <p class="tx-review-remarks">{previewTransaction.storeName}</p>
                                {#if previewTransaction.remarks && previewTransaction.remarks !== previewTransaction.storeName}
                                    <p class="tx-review-desc">{previewTransaction.remarks}</p>
                                {/if}
                            </div>
                        </div>
                        <div class="tx-review-meta">
                            <span>{formType}</span>
                            <span>·</span>
                            <span>{formatDisplayDate(formDate)}, {formatDisplayTime(formTime)}</span>
                            <span>·</span>
                            <span>
								{formRoleLabel}
                                <strong>{formUser}</strong>
							</span>
                        </div>
                        {#if formNotes.trim()}
                            <p class="tx-review-notes">{formNotes.trim()}</p>
                        {/if}
                        {#if formEvidenceFile && evidencePreviewUrl}
                            <button
                                    type="button"
                                    class="tx-review-evidence-btn"
                                    onclick={() => (showEvidencePreview = true)}
                            >
                                {#if formEvidenceFile.type.startsWith('image/')}
                                    <img
                                            src={evidencePreviewUrl}
                                            alt={formEvidenceFile.name}
                                            class="tx-review-evidence-thumb"
                                    />
                                {:else}
                                    <span class="tx-review-evidence-icon">{@render icon('paperclip', 13)}</span>
                                {/if}
                                <span class="tx-review-evidence-name">{formEvidenceFile.name}</span>
                                <span class="tx-review-evidence-action">
                                    {@render icon('eye', 13)}
                                    <span>View</span>
                                </span>
                            </button>
                        {/if}
                    </div>

                    <!-- Transaction breakdown -->
                    <div class="tx-review-section">
                        <p class="tx-modal-label">Transaction Breakdown</p>
                        <div class="tx-review-table">
                            <div class="tx-review-row head">
                                <span>Item</span>
                                <span>Qty</span>
                                <span>Amount</span>
                            </div>
                            {#each allocation.lines as line (line.id)}
                                <div class="tx-review-row" class:others={line.isOthers}>
                                    <span class="tx-review-item-name">
                                        <strong>{line.name}</strong>
                                        {#if line.isOthers && formItems.filter((i) => i.name.trim()).length === 0}
                                            <em>No items added</em>
                                        {:else if line.isOthers}
                                            <em>Not covered by items above</em>
                                        {:else if line.qty > 1}
                                            <em>{line.qty} × {formatPlainAmount(line.unitPrice, formCurrency)}</em>
                                        {/if}
                                        {#if allocation.participants.length > 1}
                                            <small>
                                                {#if line.taggedCount > 0 || line.group.length < allocation.participants.length}
                                                    {line.group.join(', ')} · {formatPlainAmount(
                                                    line.price / line.group.length,
                                                    formCurrency
                                                )} each
                                                {:else}
                                                    Everyone ({line.group.length}) · {formatPlainAmount(
                                                    line.price / line.group.length,
                                                    formCurrency
                                                )} each
                                                {/if}
                                            </small>
                                        {/if}
                                    </span>
                                    <span class="num">{line.qty}</span>
                                    <span class="num">{formatPlainAmount(line.price, formCurrency)}</span>
                                </div>
                            {/each}
                            {#if allocation.totalPartial > 0}
                                <div class="tx-review-row others">
                                    <span class="tx-review-item-name">
                                        <strong>Subtotal</strong>
                                    </span>
                                    <span></span>
                                    <span class="num">{formatPlainAmount(allocation.totalAmount, formCurrency)}</span>
                                </div>
                                <div class="tx-review-row partial-deduction">
                                    <span class="tx-review-item-name">
                                        <strong>Partial Payments (−)</strong>
                                        <small>{allocation.validPartialPayments.length} {allocation.validPartialPayments.length === 1 ? 'entry' : 'entries'}</small>
                                    </span>
                                    <span></span>
                                    <span class="num">−{formatPlainAmount(allocation.totalPartial, formCurrency)}</span>
                                </div>
                            {/if}
                            <div class="tx-review-row foot">
                                <span>Total</span>
                                <span></span>
                                <span class="num">{formatPlainAmount(allocation.netTotalAmount, formCurrency)}</span>
                            </div>
                        </div>
                    </div>

                    {#if allocation.validPartialPayments.length > 0}
                        <div class="tx-review-section">
                            <p class="tx-modal-label">Partial Payments</p>
                            <div class="tx-partial-review-list">
                                {#each allocation.validPartialPayments as pp (pp.id)}
                                    {@const meta = resolveUserMeta(pp.user)}
                                    <div class="tx-partial-review-item">
                                        <div class="tx-partial-review-left">
                                            <span
                                                    class="tx-chip-avatar"
                                                    style="background-color: {meta.avatarBg}; color: {meta.avatarColor};"
                                            >
                                                {meta.initials}
                                            </span>
                                            <div>
                                                <div class="tx-partial-review-title">
                                                    <strong>{pp.user}</strong>
                                                    <span class="tx-partial-type-badge" class:offset={pp.method === 'Offset'}>
                                                        {pp.method}
                                                    </span>
                                                </div>
                                                {#if pp.method === 'Offset' && pp.note}
                                                    <p class="tx-partial-review-note">{pp.note}</p>
                                                {/if}
                                            </div>
                                        </div>
                                        <span class="tx-partial-review-amt">
                                            −{formatPlainAmount(pp.amount, formCurrency)}
                                        </span>
                                    </div>
                                {/each}
                            </div>
                        </div>
                    {/if}

                    <!-- Per-person split -->
                    <div class="tx-review-section">
                        <div class="tx-label-row">
                            <p class="tx-modal-label">
                                {allocation.participants.length > 1 ? 'Split Per Person' : 'Allocation'}
                            </p>
                            {#if allocation.participants.length > 1}
                                <span class="tx-split-hint">{allocation.headcount} people</span>
                            {/if}
                        </div>

                        <div class="tx-person-list">
                            {#each allocation.participants as person (person)}
                                {@const meta = resolveUserMeta(person)}
                                {@const personUserId = modalUsers.find((u) => u.name === person)?.accountId ?? person}
                                {@const isDebtor = allocation.debt_summary[personUserId] !== undefined}
                                <div class="tx-person-card">
                                    <div class="tx-person-head">
                                        <div class="tx-person-id">
											<span
                                                    class="tx-chip-avatar big"
                                                    style="background-color: {meta.avatarBg}; color: {meta.avatarColor};"
                                            >
												{meta.initials}
											</span>
                                            <div>
                                                <strong>{person}</strong>
                                                <small>
                                                    {#if allocation.participants.length > 1}
                                                        {#if formRoleLabel === 'Paid by'}
                                                            {person === formUser
                                                                ? 'Paid the bill · own share'
                                                                : `Owes ${formUser === 'You' ? 'you' : formUser}`}
                                                        {:else if formRoleLabel === 'Owes you'}
                                                            {person === 'You' ? 'Your share' : 'Owes you'}
                                                        {:else}
                                                            You owe
                                                        {/if}
                                                    {:else}
                                                        {formRoleLabel === 'Owes you'
                                                            ? 'Owes you'
                                                            : formRoleLabel === 'You owe'
                                                                ? 'You owe'
                                                                : formRoleLabel === 'Income'
                                                                    ? 'Income received'
                                                                    : formRoleLabel === 'Investment'
                                                                        ? 'Investment inflow'
                                                                        : 'Paid by'}
                                                    {/if}
                                                </small>
                                            </div>
                                        </div>
                                        <span class="tx-person-total" class:owes={isDebtor && person !== 'You'}>
											{formatPlainAmount(
                                                Math.max(
                                                    0,
                                                    (allocation.rounded[person] ?? 0) -
                                                        (allocation.partialByUser[person] ?? 0)
                                                ),
                                                formCurrency
                                            )}
										</span>
                                    </div>

                                    {#if allocation.perPersonLines[person]?.length}
                                        <ul class="tx-person-lines">
                                            {#each allocation.perPersonLines[person] as pl, i (pl.name + i)}
                                                <li class:others={pl.isOthers}>
                                                    <span>{pl.name}{#if !pl.isOthers} x {pl.qty}{/if}</span>
                                                    <span class="num">{formatPlainAmount(pl.amount, formCurrency)}</span>
                                                </li>
                                            {/each}
                                            {#if (allocation.partialByUser[person] ?? 0) > 0}
                                                <li class="partial-line">
                                                    <span>Partial payment</span>
                                                    <span class="num">−{formatPlainAmount(allocation.partialByUser[person], formCurrency)}</span>
                                                </li>
                                            {/if}
                                        </ul>
                                    {/if}
                                </div>
                            {/each}
                        </div>

                        {#if hasSplit}
                            <div class="tx-review-recap">
                                <div>
                                    <span>Your share</span>
                                    <strong>{formatPlainAmount(allocation.payorShare, formCurrency)}</strong>
                                </div>
                                <div>
                                    <span>Total owed to you</span>
                                    <strong class="receivable">
                                        {formatPlainAmount(allocation.totalReceivable, formCurrency)}
                                    </strong>
                                </div>
                            </div>
                        {/if}
                    </div>

                    {#if saveError}
                        <p class="tx-form-error" role="alert">{saveError}</p>
                    {/if}

                    <div class="tx-modal-actions between">
                        <button
                                type="button"
                                class="tx-modal-cancel with-icon"
                                disabled={isBusy}
                                onclick={goBackToEdit}
                        >
                            {@render icon('back', 14)}
                            <span>Back to edit</span>
                        </button>
                        <button
                                type="button"
                                class="tx-modal-done"
                                disabled={isBusy}
                                onclick={handleSaveTransaction}
                        >
                            {saveStage === 'uploading'
                                ? 'Uploading evidence...'
                                : saveStage === 'saving'
                                  ? 'Saving transaction...'
                                  : 'Save Transaction'}
                        </button>
                    </div>
                </div>
            {/if}
        </div>
    </div>

    {#if showEvidencePreview && formEvidenceFile && evidencePreviewUrl}
        <div
                class="tx-lightbox-backdrop"
                role="presentation"
                onclick={(e) => {
				if (e.target === e.currentTarget) showEvidencePreview = false;
			}}
        >
            <div
                    class="tx-lightbox"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="tx-lightbox-title"
            >
                <div class="tx-lightbox-top">
                    <div class="tx-lightbox-meta">
                        <span class="tx-lightbox-icon">{@render icon('paperclip', 15)}</span>
                        <div class="tx-lightbox-text">
                            <p id="tx-lightbox-title" class="tx-lightbox-name">{formEvidenceFile.name}</p>
                            <p class="tx-lightbox-size">
                                {(formEvidenceFile.size / 1024).toFixed(1)} KB · {formEvidenceFile.type || 'Attachment'}
                            </p>
                        </div>
                    </div>
                    <button
                            type="button"
                            class="tx-modal-close"
                            aria-label="Close file preview"
                            onclick={() => (showEvidencePreview = false)}
                    >
                        {@render icon('close', 16)}
                    </button>
                </div>

                <div class="tx-lightbox-body">
                    {#if formEvidenceFile.type.startsWith('image/')}
                        <img
                                src={evidencePreviewUrl}
                                alt={formEvidenceFile.name}
                                class="tx-lightbox-img"
                        />
                    {:else if formEvidenceFile.type === 'application/pdf' || formEvidenceFile.name.toLowerCase().endsWith('.pdf')}
                        <iframe
                                src={evidencePreviewUrl}
                                title={formEvidenceFile.name}
                                class="tx-lightbox-pdf"
                        ></iframe>
                    {:else}
                        <div class="tx-lightbox-fallback">
                            {@render icon('paperclip', 24)}
                            <p>Preview is not available for this file type.</p>
                        </div>
                    {/if}
                </div>
            </div>
        </div>
    {/if}
{/if}

<style>
    .tx-add-btn {
        display: inline-flex;
        align-items: center;
        gap: 8px;
        height: 38px;
        padding: 0 16px;
        border: 0;
        border-radius: 8px;
        background: #203f3b;
        color: #ffffff;
        font-size: 12px;
        font-weight: 600;
        box-shadow: 0 4px 10px rgba(25, 55, 51, 0.13);
        transition: 0.16s ease;
    }

    .tx-add-btn:hover {
        background: #2b514c;
        transform: translateY(-1px);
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
        margin-bottom: 16px;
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
    }

    .tx-modal-close:hover {
        background: #e5e9e8;
        color: #17251f;
    }

    /* ---------- Step indicator ---------- */
    .tx-steps {
        display: flex;
        align-items: center;
        gap: 10px;
        margin-bottom: 20px;
        font-size: 11px;
        font-weight: 600;
        color: #8a938e;
    }

    .tx-step {
        display: inline-flex;
        align-items: center;
        gap: 7px;
    }

    .tx-step-dot {
        width: 20px;
        height: 20px;
        border-radius: 9999px;
        display: grid;
        place-items: center;
        font-size: 10px;
        font-weight: 700;
        background: #eef1f0;
        color: #8a938e;
    }

    .tx-step.active {
        color: #17251f;
    }

    .tx-step.active .tx-step-dot {
        background: #203f3b;
        color: #ffffff;
    }

    .tx-step.done {
        color: #416e64;
    }

    .tx-step.done .tx-step-dot {
        background: #e6f1ec;
        color: #203f3b;
    }

    .tx-step-line {
        flex: 1;
        height: 2px;
        border-radius: 2px;
        background: #e6eaea;
    }

    .tx-step-line.done {
        background: #648d84;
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

    .tx-label-row {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
        min-height: 20px;
        margin-bottom: 6px;
    }

    .tx-label-row .tx-modal-label,
    .tx-label-row .tx-time-preview,
    .tx-label-row .tx-split-hint {
        margin-bottom: 0;
    }

    .tx-time-preview,
    .tx-split-hint {
        font-size: 11px;
        font-weight: 600;
        color: #416e64;
        margin-bottom: 6px;
    }

    .tx-flow-badge {
        display: inline-flex;
        align-items: center;
        padding: 2px 8px;
        border-radius: 9999px;
        font-size: 10px;
        font-weight: 700;
        letter-spacing: 0.02em;
        background: #f2f4f4;
        color: #58635e;
    }

    .tx-flow-badge.positive {
        background: #e6f6ec;
        color: #15803d;
    }

    .tx-form {
        display: flex;
        flex-direction: column;
        gap: 14px;
    }

    .tx-form-section {
        display: flex;
        flex-direction: column;
        gap: 12px;
        padding: 14px;
        border-radius: 12px;
        border: 1px solid #eaeeed;
        background: #fbfcfc;
    }

    .tx-form-error {
        padding: 10px 12px;
        border-radius: 8px;
        background: #fcebea;
        color: #b94a42;
        font-size: 12px;
        font-weight: 600;
    }

    .tx-form-row.two-col {
        display: grid;
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 12px;
    }

    .tx-input,
    .tx-textarea {
        width: 100%;
        border: 1px solid #d9dfe0;
        border-radius: 8px;
        background: #ffffff;
        color: #26342e;
        font-size: 12px;
        outline: none;
        transition: border-color 0.15s, box-shadow 0.15s;
    }

    .tx-input {
        height: 40px;
        padding: 0 12px;
    }

    .tx-textarea {
        padding: 10px 12px;
        resize: vertical;
        font-family: inherit;
    }

    .tx-input:focus,
    .tx-textarea:focus,
    .tx-amount-box:focus-within {
        border-color: #648d84;
        box-shadow: 0 0 0 3px #e7f0ed;
    }

    .tx-amount-box {
        display: flex;
        align-items: center;
        height: 40px;
        border: 1px solid #d9dfe0;
        border-radius: 8px;
        background: #ffffff;
        overflow: hidden;
    }

    .tx-currency-select {
        height: 100%;
        border: 0;
        border-right: 1px solid #e6eaea;
        background: #f8faf9;
        padding: 0 10px;
        font-size: 12px;
        font-weight: 600;
        color: #34423b;
        outline: none;
        cursor: pointer;
    }

    .tx-input.plain {
        border: 0;
        box-shadow: none;
        height: 100%;
        font-weight: 600;
    }

    .tx-split-banner {
        margin-top: 8px;
        padding: 10px 12px;
        border-radius: 8px;
        background: #eef8e9;
        border: 1px solid #d4ebd0;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .tx-split-banner-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
        flex-wrap: wrap;
    }

    .tx-split-banner-main {
        display: flex;
        align-items: center;
        gap: 7px;
        font-size: 12px;
        color: #2c5c2e;
    }

    .tx-split-banner-sub {
        font-size: 11px;
        font-weight: 700;
        color: #3f8447;
    }

    .tx-split-pills {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
    }

    .tx-share-pill {
        padding: 3px 9px;
        border-radius: 9999px;
        background: #ffffff;
        border: 1px solid #cbe4c7;
        font-size: 11px;
        color: #2c5c2e;
        font-variant-numeric: tabular-nums;
    }

    .tx-chip-group {
        display: flex;
        flex-wrap: wrap;
        gap: 8px;
    }

    .tx-user-chip {
        display: inline-flex;
        align-items: center;
        gap: 7px;
        padding: 6px 11px 6px 7px;
        border-radius: 9999px;
        border: 1px solid #dce2df;
        background: #ffffff;
        font-size: 12px;
        font-weight: 600;
        color: #34423b;
        transition: 0.14s ease;
    }

    .tx-user-chip:hover {
        border-color: #648d84;
        background: #f8faf9;
    }

    .tx-user-chip.selected {
        border-color: #203f3b;
        background: #e6f1ec;
        color: #17251f;
    }

    .tx-chip-avatar {
        width: 22px;
        height: 22px;
        border-radius: 9999px;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        font-size: 9px;
        font-weight: 700;
        flex-shrink: 0;
    }

    .tx-chip-avatar.big {
        width: 32px;
        height: 32px;
        font-size: 11px;
    }

    .tx-chip-check {
        font-size: 11px;
        font-weight: 700;
        color: #203f3b;
    }

    .tx-inline-add-btn {
        display: inline-flex;
        align-items: center;
        gap: 4px;
        border: 1px solid #dce2df;
        border-radius: 6px;
        background: #f8faf9;
        padding: 3px 9px;
        margin-bottom: 6px;
        font-size: 11px;
        font-weight: 600;
        color: #203f3b;
        transition: 0.14s ease;
    }

    .tx-inline-add-btn:hover {
        border-color: #203f3b;
        background: #e6f1ec;
    }

    .tx-others-hint {
        padding: 10px 12px;
        border-radius: 8px;
        border: 1px dashed #d5dcd9;
        background: #fafbfa;
        font-size: 11px;
        color: #6c7672;
    }

    .tx-others-hint strong {
        color: #825207;
    }

    .tx-dynamic-items {
        display: flex;
        flex-direction: column;
        gap: 10px;
        padding: 12px;
        border-radius: 10px;
        border: 1px solid #e2e7e5;
        background: #fafbfa;
    }

    .tx-dynamic-item-card {
        display: flex;
        flex-direction: column;
        gap: 8px;
        padding: 10px;
        border-radius: 8px;
        border: 1px solid #e6eae8;
        background: #ffffff;
    }

    .tx-dynamic-item-card.others-card {
        border-style: dashed;
        border-color: #dfd0a6;
        background: #fffdf5;
    }

    .tx-others-title {
        display: inline-flex;
        align-items: center;
        gap: 8px;
        font-size: 12px;
        font-weight: 700;
        color: #6b490c;
    }

    .tx-others-title strong {
        font-variant-numeric: tabular-nums;
        color: #17251f;
    }

    .tx-item-line-total {
        display: flex;
        align-items: center;
        justify-content: flex-end;
        gap: 6px;
        font-size: 11px;
        color: #6c7672;
        font-variant-numeric: tabular-nums;
    }

    .tx-item-line-total strong {
        color: #203f3b;
    }

    .tx-dynamic-row {
        display: grid;
        grid-template-columns: minmax(0, 1fr) 62px 100px 32px;
        gap: 8px;
        align-items: center;
    }

    .tx-input.item-name,
    .tx-input.item-qty,
    .tx-input.item-price {
        height: 36px;
    }

    .tx-input.item-qty {
        text-align: center;
        padding: 0 6px;
    }

    .tx-input.item-price {
        text-align: right;
        font-variant-numeric: tabular-nums;
    }

    .tx-item-remove {
        width: 32px;
        height: 36px;
        border: 1px solid #e4e7e6;
        border-radius: 7px;
        background: #ffffff;
        color: #929a96;
        display: grid;
        place-items: center;
        transition: 0.14s ease;
    }

    .tx-item-remove:hover {
        border-color: #f3c6c3;
        background: #fcebea;
        color: #b94a42;
    }

    .tx-item-tags-section {
        display: flex;
        flex-direction: column;
        gap: 6px;
        padding-top: 8px;
        border-top: 1px dashed #edf0ee;
    }

    .tx-item-tags-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
    }

    .tx-item-assign-label {
        font-size: 11px;
        font-weight: 600;
        color: #6c7672;
    }

    .tx-reset-tags-btn {
        border: 0;
        background: transparent;
        padding: 0;
        font-size: 10px;
        font-weight: 700;
        color: #416e64;
        text-decoration: underline;
    }

    .tx-mini-tag-list {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
    }

    .tx-mini-tag {
        display: inline-flex;
        align-items: center;
        gap: 5px;
        height: 26px;
        padding: 0 9px;
        border-radius: 9999px;
        border: 1px solid #dce2df;
        background: #f8faf9;
        font-size: 11px;
        font-weight: 600;
        color: #58635e;
        transition: 0.13s ease;
    }

    .tx-mini-tag:hover {
        border-color: #9bb3aa;
        background: #ffffff;
    }

    .tx-mini-tag.active {
        border-color: #d9a441;
        background: #fff7e0;
        color: #825207;
    }

    .tx-mini-tag.others-pill.active {
        border-color: #203f3b;
        background: #e6f1ec;
        color: #17251f;
    }

    .tx-mini-dot {
        width: 6px;
        height: 6px;
        border-radius: 9999px;
    }

    .tx-items-subtotal-bar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding-top: 4px;
        font-size: 11px;
        color: #58635e;
    }

    .tx-items-subtotal-bar strong {
        color: #17251f;
        font-variant-numeric: tabular-nums;
    }

    .tx-items-hint {
        color: #828b86;
    }

    .tx-no-users-hint {
        padding: 10px 12px;
        border-radius: 8px;
        border: 1px dashed #d5dcd9;
        background: #fafbfa;
        font-size: 11px;
        color: #6c7672;
    }

    .tx-debt-summary-box {
        margin-top: 2px;
        padding: 10px 12px;
        border-radius: 8px;
        border: 1px solid #d4ebd0;
        background: #eef8e9;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .tx-debt-summary-head {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
    }

    .tx-debt-summary-title {
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.08em;
        color: #2c5c2e;
    }

    .tx-debt-summary-sub {
        font-size: 11px;
        font-weight: 600;
        color: #3f8447;
    }

    .tx-debt-summary-list {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
    }

    .tx-debt-summary-pill {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        padding: 4px 10px;
        border-radius: 9999px;
        border: 1px solid #cbe4c7;
        background: #ffffff;
        font-size: 11px;
        color: #2c5c2e;
        font-variant-numeric: tabular-nums;
    }

    .tx-file-drop {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 12px 14px;
        border: 1px dashed #c8d2d0;
        border-radius: 10px;
        background: #f8faf9;
        cursor: pointer;
        transition: 0.15s ease;
    }

    .tx-file-drop:hover {
        border-color: #648d84;
        background: #eef5f2;
    }

    .tx-file-icon {
        width: 34px;
        height: 34px;
        border-radius: 8px;
        background: #e1ece8;
        color: #203f3b;
        display: grid;
        place-items: center;
        flex-shrink: 0;
    }

    .tx-file-copy {
        min-width: 0;
        flex: 1;
    }

    .tx-file-copy strong {
        display: block;
        font-size: 12px;
        font-weight: 600;
        color: #26342e;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .tx-file-copy span {
        display: block;
        margin-top: 2px;
        font-size: 11px;
        color: #828b86;
    }

    .tx-file-clear {
        border: 1px solid #dce0e2;
        border-radius: 6px;
        background: #ffffff;
        padding: 4px 8px;
        font-size: 11px;
        font-weight: 600;
        color: #b94a42;
    }

    .sr-only {
        position: absolute;
        width: 1px;
        height: 1px;
        padding: 0;
        margin: -1px;
        overflow: hidden;
        clip: rect(0, 0, 0, 0);
        border: 0;
    }

    .tx-modal-actions {
        display: flex;
        justify-content: flex-end;
        gap: 10px;
        margin-top: 8px;
    }

    .tx-modal-actions.between {
        justify-content: space-between;
    }

    .tx-modal-cancel {
        height: 38px;
        padding: 0 16px;
        border: 1px solid #dce0e2;
        border-radius: 8px;
        background: #ffffff;
        color: #667078;
        font-size: 12px;
        font-weight: 600;
    }

    .tx-modal-cancel.with-icon {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        padding: 0 14px 0 10px;
    }

    .tx-modal-cancel:hover:not(:disabled) {
        background: #f8faf9;
    }

    .tx-modal-cancel:disabled {
        opacity: 0.55;
        cursor: not-allowed;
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
    }

    .tx-modal-done:hover:not(:disabled) {
        background: #2b514c;
    }

    .tx-modal-done:disabled {
        opacity: 0.65;
        cursor: wait;
    }

    /* ---------- Review step ---------- */
    .tx-review {
        display: flex;
        flex-direction: column;
        gap: 18px;
    }

    .tx-review-summary {
        padding: 14px 16px;
        border-radius: 12px;
        border: 1px solid #d4ebd0;
        background: #f3faf0;
    }

    .tx-review-summary-top {
        display: flex;
        align-items: flex-start;
        justify-content: space-between;
        gap: 10px;
    }

    .tx-review-total {
        font-size: 26px;
        font-weight: 700;
        letter-spacing: -0.02em;
        color: #17251f;
        font-variant-numeric: tabular-nums;
    }

    .tx-review-total.positive {
        color: #15803d;
    }

    .tx-status-badge {
        padding: 3px 10px;
        border-radius: 9999px;
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.06em;
        background: #e6f1ec;
        color: #203f3b;
    }

    .tx-status-badge.unpaid {
        background: #fff1d6;
        color: #825207;
    }

    .tx-status-badge.partial {
        background: #e8eefc;
        color: #365099;
    }

    .tx-type-status-inline {
        display: inline-flex;
        align-items: center;
        gap: 6px;
    }

    .tx-status-label {
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.06em;
        color: #8a938e;
    }

    .tx-status-select {
        height: 26px;
        padding: 0 8px;
        border-radius: 6px;
        border: 1px solid #dce2df;
        background: #f8faf9;
        font-size: 11px;
        font-weight: 600;
        color: #26342e;
        outline: none;
        cursor: pointer;
        transition: border-color 0.14s;
    }

    .tx-status-select:focus {
        border-color: #648d84;
    }

    .tx-type-pills {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
    }

    .tx-type-pill {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        height: 32px;
        padding: 0 11px;
        border-radius: 8px;
        border: 1px solid #dce2df;
        background: #ffffff;
        font-size: 11.5px;
        font-weight: 600;
        color: #384841;
        cursor: pointer;
        transition: 0.14s ease;
    }

    .tx-type-pill:hover {
        border-color: #648d84;
        background: #f8faf9;
        color: #1a2722;
    }

    .tx-type-pill.active {
        border-color: #203f3b;
        background: #203f3b;
        color: #ffffff;
        box-shadow: 0 2px 6px rgba(32, 63, 59, 0.16);
    }

    .tx-label-with-count {
        display: inline-flex;
        align-items: center;
        gap: 7px;
    }

    .tx-store-count-badge {
        font-size: 10px;
        font-weight: 600;
        padding: 1px 7px;
        border-radius: 9999px;
        background: #eef2f1;
        color: #586660;
    }

    .tx-store-header-actions {
        display: inline-flex;
        align-items: center;
        gap: 10px;
    }

    .tx-toggle-stores-btn {
        background: #f1f4f3;
        border: 1px solid #dce2df;
        border-radius: 9999px;
        font-size: 10.5px;
        font-weight: 600;
        color: #2b514c;
        cursor: pointer;
        padding: 2px 9px;
        transition: 0.14s ease;
    }

    .tx-toggle-stores-btn:hover {
        background: #e6f1ec;
        border-color: #648d84;
        color: #17251f;
    }

    .tx-toggle-stores-btn.active {
        background: #e6f1ec;
        border-color: #203f3b;
        color: #17251f;
    }

    .tx-store-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(90px, 1fr));
        gap: 8px;
    }

    .tx-store-tile {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 4px;
        padding: 8px 6px;
        min-height: 68px;
        border-radius: 10px;
        border: 1px solid #dce2df;
        background: #ffffff;
        cursor: pointer;
        transition: 0.14s ease;
    }

    .tx-store-tile:hover {
        border-color: #648d84;
        background: #f8faf9;
    }

    .tx-store-tile.active {
        border-color: #203f3b;
        background: #e6f1ec;
        box-shadow: 0 0 0 2px rgba(32, 63, 59, 0.12);
    }

    .tx-store-tile-name {
        font-size: 11px;
        font-weight: 600;
        color: #26342e;
        line-height: 1.1;
        text-align: center;
        max-width: 100%;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .tx-store-tile-badge {
        font-size: 8.5px;
        font-weight: 700;
        letter-spacing: 0.03em;
        text-transform: uppercase;
        padding: 1px 4px;
        border-radius: 3px;
        background: #fef3c7;
        color: #92400e;
        line-height: 1;
    }

    .mt-2 {
        margin-top: 8px;
    }

    .tx-review-store {
        display: flex;
        align-items: center;
        gap: 10px;
        margin-top: 10px;
    }

    .tx-review-remarks {
        font-size: 13px;
        font-weight: 600;
        color: #26342e;
    }

    .tx-review-desc {
        margin-top: 2px;
        font-size: 11px;
        color: #58635e;
    }

    .tx-review-meta {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
        margin-top: 4px;
        font-size: 11px;
        color: #6c7672;
    }

    .tx-review-meta strong {
        color: #26342e;
    }

    .tx-review-notes {
        margin-top: 8px;
        padding-top: 8px;
        border-top: 1px dashed #cfe3cb;
        font-size: 11px;
        color: #58635e;
    }

    .tx-review-evidence-btn {
        margin-top: 10px;
        width: 100%;
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 7px 10px;
        border: 1px solid #cbe4c7;
        border-radius: 9px;
        background: #ffffff;
        color: #26342e;
        font-size: 11px;
        font-weight: 600;
        text-align: left;
        cursor: pointer;
        transition: border-color 0.14s ease, background 0.14s ease;
    }

    .tx-review-evidence-btn:hover {
        border-color: #648d84;
        background: #f8faf9;
    }

    .tx-review-evidence-thumb {
        width: 30px;
        height: 30px;
        border-radius: 6px;
        object-fit: cover;
        border: 1px solid #dce2df;
        flex-shrink: 0;
    }

    .tx-review-evidence-icon {
        width: 30px;
        height: 30px;
        border-radius: 6px;
        background: #e6f1ec;
        color: #203f3b;
        display: grid;
        place-items: center;
        flex-shrink: 0;
    }

    .tx-review-evidence-name {
        flex: 1;
        min-width: 0;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .tx-review-evidence-action {
        display: inline-flex;
        align-items: center;
        gap: 4px;
        padding: 4px 8px;
        border-radius: 6px;
        background: #eef5f2;
        color: #203f3b;
        font-size: 10px;
        font-weight: 700;
        flex-shrink: 0;
    }

    .tx-review-section {
        display: flex;
        flex-direction: column;
    }

    .tx-review-table {
        border: 1px solid #e2e7e5;
        border-radius: 10px;
        overflow: hidden;
    }

    .tx-review-row {
        display: grid;
        grid-template-columns: minmax(0, 1fr) 44px 100px;
        gap: 8px;
        align-items: start;
        padding: 10px 12px;
        font-size: 12px;
        color: #34423b;
        border-bottom: 1px solid #eef1f0;
    }

    .tx-review-row:last-child {
        border-bottom: 0;
    }

    .tx-review-row.head {
        padding: 7px 12px;
        background: #f8faf9;
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.08em;
        color: #8a938e;
    }

    .tx-review-row.head span:not(:first-child),
    .tx-review-row .num {
        text-align: right;
    }

    .tx-review-row.others {
        background: #fffbef;
    }

    .tx-review-row.foot {
        background: #f8faf9;
        font-weight: 700;
        color: #17251f;
    }

    .tx-review-item-name {
        display: flex;
        flex-direction: column;
        gap: 2px;
        min-width: 0;
    }

    .tx-review-item-name em {
        font-size: 10px;
        font-style: normal;
        color: #a2792a;
    }

    .tx-review-item-name small {
        font-size: 10px;
        color: #828b86;
    }

    .num {
        font-variant-numeric: tabular-nums;
    }

    .tx-person-list {
        display: flex;
        flex-direction: column;
        gap: 10px;
    }

    .tx-person-card {
        padding: 12px 14px;
        border: 1px solid #e2e7e5;
        border-radius: 10px;
        background: #ffffff;
    }

    .tx-person-head {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 10px;
    }

    .tx-person-id {
        display: flex;
        align-items: center;
        gap: 10px;
    }

    .tx-person-id strong {
        display: block;
        font-size: 13px;
        color: #17251f;
    }

    .tx-person-id small {
        display: block;
        font-size: 10px;
        color: #828b86;
    }

    .tx-person-total {
        font-size: 15px;
        font-weight: 700;
        color: #17251f;
        font-variant-numeric: tabular-nums;
    }

    .tx-person-total.owes {
        color: #3f8447;
    }

    .tx-person-lines {
        list-style: none;
        margin: 10px 0 0;
        padding: 8px 0 0;
        border-top: 1px dashed #edf0ee;
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .tx-person-lines li {
        display: flex;
        justify-content: space-between;
        gap: 8px;
        font-size: 11px;
        color: #58635e;
    }

    .tx-person-lines li.others {
        color: #a2792a;
    }

    .tx-review-recap {
        display: grid;
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 10px;
        margin-top: 10px;
    }

    .tx-review-recap > div {
        display: flex;
        flex-direction: column;
        gap: 2px;
        padding: 10px 12px;
        border-radius: 8px;
        background: #f8faf9;
        border: 1px solid #e6eaea;
    }

    .tx-review-recap span {
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.06em;
        color: #8a938e;
    }

    .tx-review-recap strong {
        font-size: 14px;
        color: #17251f;
        font-variant-numeric: tabular-nums;
    }

    .tx-review-recap strong.receivable {
        color: #3f8447;
    }

    /* ---------- Evidence lightbox ---------- */
    .tx-lightbox-backdrop {
        position: fixed;
        inset: 0;
        z-index: 80;
        background: rgba(12, 27, 25, 0.72);
        backdrop-filter: blur(4px);
        display: grid;
        place-items: center;
        padding: 24px;
        animation: txFade 0.15s ease;
    }

    .tx-lightbox {
        width: 100%;
        max-width: 760px;
        max-height: 88vh;
        display: flex;
        flex-direction: column;
        background: #ffffff;
        border: 1px solid #dfe5e3;
        border-radius: 16px;
        overflow: hidden;
        box-shadow: 0 28px 90px rgba(8, 20, 18, 0.38);
        animation: txRise 0.18s ease;
    }

    .tx-lightbox-top {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        padding: 14px 18px;
        border-bottom: 1px solid #eaeeed;
        background: #fafbfa;
    }

    .tx-lightbox-meta {
        display: flex;
        align-items: center;
        gap: 10px;
        min-width: 0;
    }

    .tx-lightbox-icon {
        width: 32px;
        height: 32px;
        border-radius: 8px;
        background: #e6f1ec;
        color: #203f3b;
        display: grid;
        place-items: center;
        flex-shrink: 0;
    }

    .tx-lightbox-text {
        min-width: 0;
    }

    .tx-lightbox-name {
        font-size: 13px;
        font-weight: 700;
        color: #17251f;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .tx-lightbox-size {
        font-size: 11px;
        color: #7c8681;
    }

    .tx-lightbox-body {
        padding: 16px;
        background: #f2f5f4;
        display: flex;
        align-items: center;
        justify-content: center;
        overflow: auto;
        min-height: 240px;
    }

    .tx-lightbox-img {
        max-width: 100%;
        max-height: calc(88vh - 104px);
        object-fit: contain;
        border-radius: 8px;
        background: #ffffff;
        box-shadow: 0 6px 24px rgba(16, 32, 29, 0.12);
    }

    .tx-lightbox-pdf {
        width: 100%;
        height: min(72vh, 640px);
        border: 0;
        border-radius: 8px;
        background: #ffffff;
    }

    .tx-lightbox-fallback {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 8px;
        padding: 32px 16px;
        color: #6c7672;
        font-size: 12px;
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

    .tx-partial-card {
        gap: 8px;
    }

    .tx-partial-row {
        display: grid;
        grid-template-columns: minmax(0, 1fr) auto 108px 34px;
        gap: 8px;
        align-items: center;
    }

    .tx-partial-user {
        min-width: 0;
    }

    .tx-partial-method-toggle {
        display: inline-flex;
        border: 1px solid #dce2df;
        border-radius: 8px;
        background: #f5f7f6;
        padding: 2px;
        gap: 2px;
    }

    .tx-method-pill {
        height: 30px;
        padding: 0 10px;
        border: 0;
        border-radius: 6px;
        background: transparent;
        font-size: 11px;
        font-weight: 600;
        color: #58635e;
        cursor: pointer;
        transition: 0.14s ease;
    }

    .tx-method-pill.active {
        background: #203f3b;
        color: #ffffff;
    }

    .tx-partial-amount {
        text-align: right;
        font-variant-numeric: tabular-nums;
    }

    .tx-partial-note {
        font-size: 12px;
    }

    .tx-review-row.partial-deduction {
        color: #2c5c2e;
        background: #f4faf4;
    }

    .tx-partial-review-list {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .tx-partial-review-item {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        padding: 9px 12px;
        border-radius: 9px;
        border: 1px solid #dce5e1;
        background: #f8faf9;
    }

    .tx-partial-review-left {
        display: flex;
        align-items: center;
        gap: 10px;
        min-width: 0;
    }

    .tx-partial-review-title {
        display: flex;
        align-items: center;
        gap: 6px;
        font-size: 12px;
        color: #17251f;
    }

    .tx-partial-type-badge {
        font-size: 9.5px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.04em;
        padding: 1px 6px;
        border-radius: 9999px;
        background: #e6f1ec;
        color: #203f3b;
    }

    .tx-partial-type-badge.offset {
        background: #fff1d6;
        color: #825207;
    }

    .tx-partial-review-note {
        margin-top: 2px;
        font-size: 11px;
        color: #58635e;
    }

    .tx-partial-review-amt {
        font-size: 12px;
        font-weight: 700;
        color: #2c5c2e;
        font-variant-numeric: tabular-nums;
        white-space: nowrap;
    }

    .tx-person-lines li.partial-line {
        color: #2c5c2e;
        font-weight: 600;
    }

    @media (max-width: 767px) {
        .tx-form-row.two-col {
            grid-template-columns: 1fr;
        }
        .tx-dynamic-row {
            grid-template-columns: minmax(0, 1fr) 56px 88px 32px;
        }
        .tx-partial-row {
            grid-template-columns: minmax(0, 1fr) 34px;
        }
        .tx-partial-method-toggle {
            grid-column: 1 / -1;
            justify-self: start;
        }
        .tx-partial-amount {
            grid-column: 1 / -1;
        }
        .tx-review-row {
            grid-template-columns: minmax(0, 1fr) 36px 84px;
        }
    }
</style>