<script lang="ts">
    import "../app.css";
    import Sidebar from "$lib/components/Sidebar.svelte";
    import Icon from "$lib/components/Icon.svelte";

    let { children } = $props();
    let query = $state("");
</script>

<div class="app-shell">
    <Sidebar />

    <main>
        <header class="topbar">
            <div class="search-wrap">
                <Icon name="search" />
                <input
                        bind:value={query}
                        placeholder="Search your space..."
                        aria-label="Search your space"
                />
                <kbd>⌘ K</kbd>
            </div>
            <div class="top-actions">
                <button class="icon-btn" aria-label="Notifications">
                    <Icon name="bell" />
                    <span class="notification-dot"></span>
                </button>
                <button class="add-button">
                    <Icon name="plus" size={17} /> Add new
                </button>
            </div>
        </header>

        <div class="content">
            {@render children()}
        </div>
    </main>
</div>