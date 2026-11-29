<script lang="ts">
    import { onMount } from "svelte";
    import { page } from "$app/state";
    import { goto } from "$app/navigation";
    import Icon from "$lib/components/Icon.svelte";
    import logo from "$lib/assets/pop-logo.png";
    import { WORKSPACES } from "$lib/config/workspaces";
    import {
        accountsStore,
        getInitials,
        getAvatarColor
    } from "$lib/stores/accounts.svelte";

    onMount(() => {
        accountsStore.init();
    });

    let activeWorkspaceId = $derived(
        page.url.pathname.startsWith("/health") ? "health" : "finance"
    );
    let currentWorkspace = $derived(WORKSPACES[activeWorkspaceId]);

    // Filter workspaces by active role's decoded Base64 `role_access` (fallback to all if no user yet)
    let visibleWorkspaces = $derived.by(() => {
        const all = Object.values(WORKSPACES);
        if (!accountsStore.activeRole) return all;
        const allowed = new Set(accountsStore.allowedWorkspaceIds);
        return all.filter((ws) => allowed.has(ws.id.toLowerCase()));
    });

    let profileMenuOpen = $state(false);
    let switchFlyoutOpen = $state(false);

    let currentUser = $derived(accountsStore.activeUser);

    function switchWorkspace(id: string) {
        const target = WORKSPACES[id];
        if (target) goto(target.defaultRoute);
    }

    function toggleProfileMenu() {
        profileMenuOpen = !profileMenuOpen;
        if (!profileMenuOpen) switchFlyoutOpen = false;
    }

    async function selectAccount(id: string) {
        try {
            await accountsStore.switchAccount(id);
        } catch (err) {
            console.error("Failed to switch account:", err);
        } finally {
            switchFlyoutOpen = false;
            profileMenuOpen = false;
        }
    }

    function handleWindowClick(event: MouseEvent) {
        const target = event.target as HTMLElement;
        if (!target.closest(".profile-menu-wrap")) {
            profileMenuOpen = false;
            switchFlyoutOpen = false;
        }
    }
</script>

<svelte:window onclick={handleWindowClick} />

<aside class="sidebar">
    <div class="brand">
        <div class="brand-logo-wrap">
            <img src={logo} alt="Pop Logo" class="brand-logo" />
        </div>
    </div>

    <nav class="primary-nav" aria-label="Primary navigation">
        <p class="nav-label">{currentWorkspace.title}</p>
        {#each currentWorkspace.nav as item (item.href)}
            <a
                    href={item.href}
                    class="nav-item"
                    class:active={page.url.pathname === item.href}
            >
                <Icon name={item.icon} />
                <span>{item.label}</span>
                {#if item.badgeCount !== undefined}
                    <span class="nav-count">{item.badgeCount}</span>
                {/if}
            </a>
        {/each}

        <p class="nav-label module-label">Modules</p>
        {#each visibleWorkspaces as ws (ws.id)}
            <button
                    class="nav-item"
                    class:active={!page.url.pathname.startsWith("/account-settings") &&
                    !page.url.pathname.startsWith("/manage-accounts") &&
                    activeWorkspaceId === ws.id}
                    onclick={() => switchWorkspace(ws.id)}
            >
                <Icon name={ws.icon} />
                <span>{ws.moduleLabel}</span>
            </button>
        {/each}
    </nav>

    <div class="sidebar-bottom">
        {#if accountsStore.loading}
            <div class="profile profile-loading" aria-busy="true">
                <div class="avatar">...</div>
                <div>
                    <strong>Loading...</strong>
                    <span>Checking profiles</span>
                </div>
            </div>
        {:else if !currentUser}
            <!-- Empty state when no user exists in SQLite -->
            <button
                    type="button"
                    class="profile profile-empty"
                    onclick={() => goto("/manage-accounts?create=1")}
            >
                <div class="avatar empty-avatar">
                    <Icon name="plus" size={16} />
                </div>
                <div>
                    <strong>Create Profile</strong>
                    <span>No local user yet</span>
                </div>
            </button>
        {:else}
            <div class="profile-menu-wrap">
                {#if profileMenuOpen}
                    <div class="discord-popover" role="menu" aria-label="User profile menu">
                        <!-- Top User Info Card -->
                        <div class="discord-card-group">
                            <div class="popover-user-header">
                                <div
                                        class="avatar"
                                        style="background: {getAvatarColor(currentUser.username)};"
                                >
                                    {getInitials(currentUser.display_name)}
                                </div>
                                <div class="popover-user-meta">
                                    <strong>{currentUser.display_name}</strong>
                                    <span>{currentUser.username} · {currentUser.role}</span>
                                </div>
                            </div>

                            <div class="popover-divider"></div>

                            <a
                                    href="/account-settings"
                                    class="popover-item"
                                    role="menuitem"
                                    onclick={() => {
                                    profileMenuOpen = false;
                                    switchFlyoutOpen = false;
                                }}
                            >
                                <Icon name="note" size={15} />
                                <span>Edit Profile</span>
                            </a>
                        </div>

                        <!-- Bottom Switch Accounts Row + Side Flyout -->
                        <div
                                class="discord-card-group switch-trigger-wrap"
                                role="none"
                                onmouseenter={() => (switchFlyoutOpen = true)}
                        >
                            <button
                                    type="button"
                                    class="popover-item switch-trigger"
                                    class:open={switchFlyoutOpen}
                                    aria-expanded={switchFlyoutOpen}
                                    onclick={() => (switchFlyoutOpen = !switchFlyoutOpen)}
                            >
                                <span class="switch-trigger-left">
                                    <Icon name="target" size={15} />
                                    <span>Switch Accounts</span>
                                </span>
                                <span class="chevron-right">›</span>
                            </button>

                            {#if switchFlyoutOpen}
                                <div class="accounts-flyout" role="menu" aria-label="Saved accounts">
                                    <div class="accounts-flyout-list">
                                        {#each accountsStore.users as acc (acc.id)}
                                            <button
                                                    type="button"
                                                    class="flyout-account-row"
                                                    role="menuitemradio"
                                                    aria-checked={acc.id === currentUser.id}
                                                    onclick={() => selectAccount(acc.id)}
                                            >
                                                <div
                                                        class="avatar small"
                                                        style="background: {getAvatarColor(acc.username)};"
                                                >
                                                    {getInitials(acc.display_name)}
                                                </div>
                                                <div class="flyout-account-meta">
                                                    <strong>{acc.display_name}</strong>
                                                    <span>{acc.username}</span>
                                                </div>
                                                {#if acc.id === currentUser.id}
                                                    <span class="active-check" title="Active account">✓</span>
                                                {/if}
                                            </button>
                                        {/each}
                                    </div>

                                    <div class="popover-divider"></div>

                                    <a
                                            href="/manage-accounts"
                                            class="popover-item manage-accounts-link"
                                            role="menuitem"
                                            onclick={() => {
                                            profileMenuOpen = false;
                                            switchFlyoutOpen = false;
                                        }}
                                    >
                                        <span>Manage Accounts</span>
                                    </a>
                                </div>
                            {/if}
                        </div>
                    </div>
                {/if}

                <!-- Main Bottom User Bar -->
                <button
                        type="button"
                        class="profile"
                        class:active={profileMenuOpen}
                        aria-expanded={profileMenuOpen}
                        aria-haspopup="menu"
                        onclick={toggleProfileMenu}
                >
                    <div
                            class="avatar"
                            style="background: {getAvatarColor(currentUser.username)};"
                    >
                        {getInitials(currentUser.display_name)}
                    </div>
                    <div>
                        <strong>{currentUser.display_name}</strong>
                        <span>{currentUser.username}</span>
                    </div>
                    <Icon name="more" />
                </button>
            </div>
        {/if}
    </div>
</aside>

<style>
    .profile-loading {
        opacity: 0.65;
        pointer-events: none;
    }

    .profile-empty {
        border: 1px dashed #c8d2d0;
        background: #f8faf9;
    }

    .profile-empty:hover {
        border-color: #648d84;
        background: #eef5f2;
    }

    .empty-avatar {
        background: #e1ece8;
        color: #203f3b;
        display: grid;
        place-items: center;
    }
</style>