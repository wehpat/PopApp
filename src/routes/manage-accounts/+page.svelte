<script lang="ts">
    import { onMount, onDestroy } from "svelte";
    import { page } from "$app/state";
    import { goto } from "$app/navigation";
    import Icon from "$lib/components/Icon.svelte";
    import { fade } from "svelte/transition";
    import { cubicOut } from "svelte/easing";
    import { debounce } from "$lib/utils/debounce";
    import {
        accountsStore,
        DEFAULT_ROLE_ID,
        getInitials,
        getAvatarColor,
        type UserAccount
    } from "$lib/stores/accounts.svelte";

    let searchQuery = $state("");
    let searchResults = $state<UserAccount[] | null>(null);
    let isSearching = $state(false);
    let latestSearchToken = 0;

    let addModalOpen = $state(false);
    let modalOrigin = $state({ x: 0, y: -120 });
    let isSubmitting = $state(false);

    // Add User Form State
    let newDisplayName = $state("");
    let newUsername = $state("");
    let newRoleId = $state(DEFAULT_ROLE_ID);
    let formErrors = $state<{ displayName?: string; username?: string }>({});

    // Show SQLite search results when actively searching; otherwise show store users
    let displayedUsers = $derived(
        searchQuery.trim() && searchResults !== null
            ? searchResults
            : accountsStore.users
    );

    const runDebouncedSearch = debounce(async (query: string) => {
        const trimmed = query.trim();
        const token = ++latestSearchToken;

        if (!trimmed) {
            searchResults = null;
            isSearching = false;
            return;
        }

        try {
            const results = await accountsStore.searchUsers(trimmed);
            if (token === latestSearchToken) {
                searchResults = results;
            }
        } catch (err) {
            console.error("Failed to search users:", err);
        } finally {
            if (token === latestSearchToken) {
                isSearching = false;
            }
        }
    }, 350);

    function handleSearchInput(event: Event) {
        const value = (event.currentTarget as HTMLInputElement).value;
        searchQuery = value;

        if (!value.trim()) {
            runDebouncedSearch.cancel();
            latestSearchToken++;
            searchResults = null;
            isSearching = false;
            return;
        }

        isSearching = true;
        runDebouncedSearch(value);
    }

    function clearSearch() {
        runDebouncedSearch.cancel();
        latestSearchToken++;
        searchQuery = "";
        searchResults = null;
        isSearching = false;
    }

    onMount(async () => {
        await accountsStore.init();
        resetForm();

        if (page.url.searchParams.get("create") === "1") {
            addModalOpen = true;
            goto("/manage-accounts", { replaceState: true, noScroll: true });
        }
    });

    onDestroy(() => {
        runDebouncedSearch.cancel();
    });

    function formatDateReadable(): string {
        return new Date().toLocaleDateString("en-US", {
            month: "short",
            day: "numeric",
            year: "numeric"
        });
    }

    function resetForm() {
        newDisplayName = "";
        newUsername = "";
        newRoleId =
            accountsStore.roles.find((r) => r.id === DEFAULT_ROLE_ID)?.id ??
            accountsStore.roles[0]?.id ??
            DEFAULT_ROLE_ID;
        formErrors = {};
    }

    function openAddModal(event?: MouseEvent) {
        resetForm();

        if (event?.currentTarget instanceof HTMLElement) {
            const rect = event.currentTarget.getBoundingClientRect();
            const btnCenterX = rect.left + rect.width / 2;
            const btnCenterY = rect.top + rect.height / 2;

            modalOrigin = {
                x: btnCenterX - window.innerWidth / 2,
                y: btnCenterY - window.innerHeight / 2
            };
        }

        addModalOpen = true;
    }

    function popFromButton(node: Element, { duration = 260 } = {}) {
        return {
            duration,
            easing: cubicOut,
            css: (t: number) => {
                const inv = 1 - t;
                const x = modalOrigin.x * inv;
                const y = modalOrigin.y * inv;
                const s = 0.72 + 0.28 * t;
                return `
                    opacity: ${t};
                    transform: translate(${x}px, ${y}px) scale(${s});
                `;
            }
        };
    }

    function closeAddModal() {
        resetForm();
        addModalOpen = false;
    }

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === "Escape" && addModalOpen) {
            closeAddModal();
        }
    }

    async function handleAddUser(event: SubmitEvent) {
        event.preventDefault();
        if (isSubmitting) return;

        const cleanDisplay = newDisplayName.trim();
        const rawUser = newUsername.trim();
        const formattedUsername = rawUser
            ? rawUser.startsWith("@")
                ? rawUser
                : `@${rawUser}`
            : "";

        formErrors = {};
        if (!cleanDisplay) {
            formErrors.displayName = "Display name is required.";
        }
        if (!formattedUsername) {
            formErrors.username = "Username is required.";
        } else if (
            accountsStore.users.some(
                (u) => u.username.toLowerCase() === formattedUsername.toLowerCase()
            )
        ) {
            formErrors.username = "Username already exists.";
        }

        if (Object.keys(formErrors).length > 0) return;

        isSubmitting = true;
        try {
            await accountsStore.createAccount({
                username: formattedUsername,
                displayName: cleanDisplay,
                roleId: newRoleId || DEFAULT_ROLE_ID,
                createdAtTs: Math.floor(Date.now() / 1000),
                createdAtReadable: formatDateReadable()
            });
            clearSearch();
            closeAddModal();
        } catch (err) {
            formErrors.username = String(err);
        } finally {
            isSubmitting = false;
        }
    }

    async function setActiveUser(id: string) {
        try {
            await accountsStore.switchAccount(id);
            if (searchQuery.trim()) {
                runDebouncedSearch(searchQuery);
            }
        } catch (err) {
            console.error("Failed to switch active user:", err);
        }
    }
</script>

<section class="welcome">
    <div>
        <p class="eyebrow">Accounts</p>
        <h1>Manage & Switch Accounts</h1>
        <p class="welcome-copy">Search local profiles, switch active sessions, or add a new user.</p>
    </div>

    <button type="button" class="add-button" onclick={openAddModal}>
        <Icon name="plus" size={16} /> Add user
    </button>
</section>

<section class="panel">
    <div class="users-toolbar">
        <div class="users-search-box">
            <Icon name="search" size={16} />
            <input
                    type="text"
                    value={searchQuery}
                    oninput={handleSearchInput}
                    placeholder="Search by display name, email, or username..."
                    aria-label="Search users"
            />
            {#if searchQuery}
                <button
                        type="button"
                        class="clear-search-btn"
                        onclick={clearSearch}
                        aria-label="Clear search"
                >
                    <Icon name="close" size={14} />
                </button>
            {/if}
        </div>

        <span class="users-count-badge">
            {#if isSearching}
                Searching...
            {:else}
                {displayedUsers.length} {displayedUsers.length === 1 ? "user" : "users"}
            {/if}
        </span>
    </div>

    <div class="users-table-wrap">
        <table class="users-table">
            <thead>
            <tr>
                <th>User</th>
                <th>Role</th>
                <th>Status</th>
                <th>Date Added</th>
                <th class="col-actions">Action</th>
            </tr>
            </thead>
            <tbody>
            {#if accountsStore.loading}
                <tr>
                    <td colspan="5" class="table-empty">Loading accounts...</td>
                </tr>
            {:else if displayedUsers.length === 0}
                <tr>
                    <td colspan="5" class="table-empty">
                        {searchQuery.trim()
                            ? `No users match "${searchQuery.trim()}".`
                            : "No users found. Click 'Add user' to create your first profile."}
                    </td>
                </tr>
            {:else}
                {#each displayedUsers as user (user.id)}
                    <tr class:is-current={user.is_active === 1}>
                        <td>
                            <div class="user-cell">
                                <div
                                        class="avatar"
                                        style="background: {getAvatarColor(user.username)};"
                                >
                                    {getInitials(user.display_name)}
                                </div>
                                <div class="user-cell-meta">
                                    <strong>{user.display_name}</strong>
                                    <span>
                                            {user.username}{user.email ? ` · ${user.email}` : ""}
                                        </span>
                                </div>
                            </div>
                        </td>
                        <td>
                            <span class="role-badge">{user.role}</span>
                        </td>
                        <td>
                                <span class="status" class:positive={user.is_active === 1}>
                                    {user.is_active === 1 ? "Active" : "Inactive"}
                                </span>
                        </td>
                        <td class="date-cell">{user.created_at_readable}</td>
                        <td class="col-actions">
                            {#if user.is_active === 1}
                                <span class="current-pill">Current</span>
                            {:else}
                                <button
                                        type="button"
                                        class="switch-row-btn"
                                        onclick={() => setActiveUser(user.id)}
                                >
                                    Switch
                                </button>
                            {/if}
                        </td>
                    </tr>
                {/each}
            {/if}
            </tbody>
        </table>
    </div>
</section>

<svelte:window onkeydown={handleKeydown} />

{#if addModalOpen}
    <div
            class="modal-backdrop"
            role="presentation"
            onmousedown={closeAddModal}
            transition:fade={{ duration: 220 }}
    >
        <div
                class="modal"
                transition:popFromButton={{ duration: 260 }}
                onmousedown={(e) => e.stopPropagation()}
                role="dialog"
                aria-modal="true"
                aria-labelledby="add-user-title"
                tabindex="-1"
        >
            <button
                    type="button"
                    class="modal-close"
                    onclick={closeAddModal}
                    aria-label="Close"
            >
                <Icon name="close" />
            </button>

            <div class="modal-symbol">
                <Icon name="sparkle" />
            </div>
            <p class="panel-kicker">Local Profile</p>
            <h2 id="add-user-title">Add a new user</h2>
            <p>Create a local profile row in your database.</p>

            <form onsubmit={handleAddUser} class="modal-form-stack" novalidate>
                <div>
                    <label for="user-display-name">Display name</label>
                    <!-- svelte-ignore a11y_autofocus -->
                    <input
                            id="user-display-name"
                            autofocus
                            bind:value={newDisplayName}
                            class:input-error={formErrors.displayName}
                            placeholder="e.g. Alex Morgan"
                    />
                    {#if formErrors.displayName}
                        <span class="field-error">{formErrors.displayName}</span>
                    {/if}
                </div>

                <div>
                    <label for="user-username">Username</label>
                    <input
                            id="user-username"
                            bind:value={newUsername}
                            class:input-error={formErrors.username}
                            placeholder="e.g. @alexm"
                    />
                    {#if formErrors.username}
                        <span class="field-error">{formErrors.username}</span>
                    {/if}
                </div>

                <div>
                    <label for="user-role">Role</label>
                    <select id="user-role" bind:value={newRoleId} class="modal-select">
                        {#if accountsStore.roles.length === 0}
                            <option value={DEFAULT_ROLE_ID}>User</option>
                        {:else}
                            {#each accountsStore.roles as roleItem (roleItem.id)}
                                <option value={roleItem.id}>{roleItem.name}</option>
                            {/each}
                        {/if}
                    </select>
                </div>

                <div class="modal-actions">
                    <button
                            type="button"
                            class="cancel-button"
                            onclick={closeAddModal}
                            disabled={isSubmitting}
                    >
                        Cancel
                    </button>
                    <button type="submit" class="add-button" disabled={isSubmitting}>
                        <Icon name="plus" size={16} />
                        {isSubmitting ? "Saving..." : "Add user"}
                    </button>
                </div>
            </form>
        </div>
    </div>
{/if}

<style>
    .users-toolbar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 14px;
        margin-bottom: 18px;
    }

    .users-search-box {
        display: flex;
        align-items: center;
        gap: 10px;
        width: min(380px, 100%);
        height: 38px;
        padding: 0 12px;
        border: 1px solid #dde1e4;
        border-radius: 8px;
        background: #f9fafb;
        color: #7d858e;
        transition: 0.15s ease;
    }

    .users-search-box:focus-within {
        background: #ffffff;
        border-color: #648d84;
        box-shadow: 0 0 0 3px #e7f0ed;
    }

    .users-search-box input {
        border: 0;
        outline: none;
        background: transparent;
        width: 100%;
        font-size: 12px;
        color: #202c35;
    }

    .clear-search-btn {
        border: 0;
        background: transparent;
        color: #8a929b;
        display: grid;
        place-items: center;
        padding: 2px;
    }

    .clear-search-btn:hover {
        color: #202c35;
    }

    .users-count-badge {
        font-size: 11px;
        font-weight: 600;
        color: #7d858e;
    }

    .users-table-wrap {
        width: 100%;
        overflow-x: auto;
    }

    .users-table {
        width: 100%;
        border-collapse: collapse;
        text-align: left;
    }

    .users-table th {
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 1.2px;
        color: #8a929b;
        padding: 10px 12px;
        border-bottom: 1px solid #e6e8eb;
    }

    .users-table td {
        padding: 14px 12px;
        border-bottom: 1px solid #edf0f2;
        vertical-align: middle;
        font-size: 12px;
        color: #303a43;
    }

    .users-table tbody tr:last-child td {
        border-bottom: 0;
    }

    .users-table tbody tr:hover {
        background: #fafbfc;
    }

    .users-table tbody tr.is-current {
        background: #f7fbf9;
    }

    .user-cell {
        display: flex;
        align-items: center;
        gap: 11px;
    }

    .user-cell-meta strong {
        display: block;
        font-size: 13px;
        font-weight: 600;
        color: #1f2a33;
    }

    .user-cell-meta span {
        display: block;
        font-size: 11px;
        color: #8a929b;
        margin-top: 2px;
    }

    .role-badge {
        display: inline-block;
        padding: 3px 9px;
        border-radius: 6px;
        background: #f0f2f4;
        color: #4b5560;
        font-size: 11px;
        font-weight: 600;
        text-transform: lowercase;
    }

    .users-table .status {
        display: inline-flex;
    }

    .date-cell {
        color: #7d858e !important;
        font-size: 11px !important;
    }

    .col-actions {
        text-align: right;
    }

    .current-pill {
        font-size: 11px;
        font-weight: 600;
        color: #388261;
    }

    .switch-row-btn {
        height: 30px;
        padding: 0 12px;
        border: 1px solid #d5dadd;
        border-radius: 7px;
        background: #ffffff;
        color: #203f3b;
        font-size: 11px;
        font-weight: 600;
        transition: 0.15s ease;
    }

    .switch-row-btn:hover {
        background: #203f3b;
        border-color: #203f3b;
        color: #ffffff;
    }

    .table-empty {
        text-align: center;
        padding: 36px 12px !important;
        color: #8a929b !important;
    }

    .modal-form-stack {
        display: flex;
        flex-direction: column;
        gap: 14px;
    }

    .modal-select {
        width: 100%;
        height: 42px;
        border: 1px solid #d9dfe0;
        border-radius: 8px;
        outline: none;
        padding: 0 12px;
        font: inherit;
        font-size: 12px;
        color: #293638;
        background: #ffffff;
    }

    .modal-select:focus {
        border-color: #648d84;
        box-shadow: 0 0 0 3px #e7f0ed;
    }

    .input-error {
        border-color: #d9534f !important;
    }

    .field-error {
        display: block;
        color: #d9534f;
        font-size: 11px;
        margin-top: 4px;
    }
</style>