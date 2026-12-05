<script lang="ts">
	import type { StoreId } from '$lib/types/transaction';

	let { storeId = 'other', size = 28 }: { storeId?: StoreId; size?: number } = $props();
</script>

<div class="store-logo" style="width: {size}px; height: {size}px;" aria-hidden="true">
	{#if storeId === 'sm'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0030FF" />
			<text x="16" y="20.5" text-anchor="middle" fill="#FFF" font-family="system-ui, sans-serif" font-weight="900" font-size="12.5" letter-spacing="-0.5">SM</text>
		</svg>
	{:else if storeId === 'dali'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#EC4899" />
			<rect x="3" y="8" width="26" height="16" rx="4" fill="#FACC15" />
			<text x="16" y="19.5" text-anchor="middle" fill="#BE185D" font-family="system-ui, sans-serif" font-weight="900" font-size="9.5">DALI</text>
		</svg>
	{:else if storeId === 'snr'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0B2B68" />
			<text x="16" y="18" text-anchor="middle" font-family="system-ui, sans-serif" font-weight="900" font-size="11" letter-spacing="-0.3">
				<tspan fill="#FFFFFF">S</tspan><tspan fill="#FACC15">&amp;</tspan><tspan fill="#FFFFFF">R</tspan>
			</text>
			<rect x="5.5" y="21" width="21" height="2" rx="1" fill="#DC2626" />
			<text x="16" y="27" text-anchor="middle" fill="#93C5FD" font-family="system-ui, sans-serif" font-weight="800" font-size="4.2" letter-spacing="0.5">MEMBERSHIP</text>
		</svg>
	{:else if storeId === 'landers'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#15803D" />
			<polygon points="16,5 18.4,11.2 25,10.6 20.8,15.6 23.4,21.8 17.2,19.4 16,25.8 14.8,19.4 8.6,21.8 11.2,15.6 7,10.6 13.6,11.2" fill="#FACC15" />
			<circle cx="16" cy="16" r="4.5" fill="#15803D" />
			<text x="16" y="19" text-anchor="middle" fill="#FACC15" font-family="system-ui, sans-serif" font-weight="900" font-size="8.5">L</text>
		</svg>
	{:else if storeId === 'puregold'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#00843D" />
			<circle cx="16" cy="14" r="7.5" fill="#FACC15" />
			<text x="16" y="17.5" text-anchor="middle" fill="#006830" font-family="system-ui, sans-serif" font-weight="900" font-size="9.5" letter-spacing="-0.4">PG</text>
			<rect x="6" y="23.5" width="20" height="2.2" rx="1.1" fill="#FACC15" />
		</svg>
	{:else if storeId === 'foodpanda'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#D70F64" />
			<circle cx="10" cy="10.5" r="3" fill="#FFFFFF" />
			<circle cx="10" cy="10.5" r="1.5" fill="#D70F64" />
			<circle cx="22" cy="10.5" r="3" fill="#FFFFFF" />
			<circle cx="22" cy="10.5" r="1.5" fill="#D70F64" />
			<circle cx="16" cy="17" r="8.5" fill="#FFFFFF" />
			<ellipse cx="13" cy="15.5" rx="1.8" ry="1.3" transform="rotate(-15 13 15.5)" fill="#D70F64" />
			<ellipse cx="19" cy="15.5" rx="1.8" ry="1.3" transform="rotate(15 19 15.5)" fill="#D70F64" />
			<ellipse cx="16" cy="19.2" rx="1.4" ry="1" fill="#D70F64" />
		</svg>
	{:else if storeId === 'grab'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#00B14F" />
			<text x="16" y="21.5" text-anchor="middle" fill="#FFF" font-family="system-ui, sans-serif" font-weight="900" font-size="16">G</text>
		</svg>
	{:else if storeId === 'public_transpo'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#1E293B" />
			<rect x="7" y="7" width="18" height="16" rx="3.5" fill="#334155" stroke="#F8FAFC" stroke-width="1.6" />
			<rect x="9.5" y="9.5" width="13" height="6.5" rx="1.5" fill="#38BDF8" />
			<circle cx="11" cy="19" r="1.5" fill="#FACC15" />
			<circle cx="21" cy="19" r="1.5" fill="#FACC15" />
			<line x1="13.5" y1="19" x2="18.5" y2="19" stroke="#F8FAFC" stroke-width="1.4" stroke-linecap="round" />
			<circle cx="9.5" cy="24.5" r="1.8" fill="#64748B" />
			<circle cx="22.5" cy="24.5" r="1.8" fill="#64748B" />
		</svg>
	{:else if storeId === 'indrive'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#00E080" />
			<text x="16" y="21" text-anchor="middle" fill="#0F172A" font-family="system-ui, sans-serif" font-weight="900" font-size="11" letter-spacing="-0.3">inD</text>
		</svg>
	{:else if storeId === 'gsm'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0D9488" />
			<text x="16" y="21" text-anchor="middle" fill="#FFFFFF" font-family="system-ui, sans-serif" font-weight="900" font-size="10.5">GSM</text>
			<polygon points="26,4 22,11 25,11 22,17 28,9 24,9" fill="#FACC15" />
		</svg>
	{:else if storeId === 'watsons'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#008289" />
			<text x="16" y="21.5" text-anchor="middle" fill="#FFFFFF" font-family="system-ui, sans-serif" font-weight="900" font-size="15">W</text>
			<rect x="7" y="23.5" width="18" height="2" rx="1" fill="#34D399" />
		</svg>
	{:else if storeId === 'mercury'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#DC2626" />
			<path d="M16 7 V25 M7 16 H25" stroke="#FFFFFF" stroke-width="4.5" stroke-linecap="square" />
			<circle cx="16" cy="16" r="3.2" fill="#FACC15" />
		</svg>
	{:else if storeId === 'generika'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#EA580C" />
			<path d="M10 22 L22 10" stroke="#2563EB" stroke-width="5" stroke-linecap="round" />
			<path d="M10 22 L16 16" stroke="#FFFFFF" stroke-width="5" stroke-linecap="round" />
		</svg>
	{:else if storeId === 'mp2'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0284C7" />
			<circle cx="16" cy="8.5" r="2.5" fill="#FACC15" />
			<text x="16" y="21.5" text-anchor="middle" fill="#FFFFFF" font-family="system-ui, sans-serif" font-weight="900" font-size="10.5">MP2</text>
		</svg>
	{:else if storeId === 'gotyme'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0F172A" />
			<circle cx="16" cy="16" r="10" fill="none" stroke="#06B6D4" stroke-width="2.8" stroke-dasharray="48 16" />
			<text x="16" y="20" text-anchor="middle" fill="#FFFFFF" font-family="system-ui, sans-serif" font-weight="900" font-size="9.5">GT</text>
		</svg>
	{:else if storeId === 'stocks'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0F172A" />
			<rect x="7" y="15" width="4" height="10" rx="1" fill="#10B981" />
			<rect x="14" y="11" width="4" height="14" rx="1" fill="#10B981" />
			<rect x="21" y="7" width="4" height="18" rx="1" fill="#10B981" />
			<path d="M7 13 L14 9 L22 5" fill="none" stroke="#34D399" stroke-width="2" stroke-linecap="round" />
		</svg>
	{:else if storeId === 'salary'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#059669" />
			<rect x="5.5" y="9.5" width="21" height="13" rx="2" fill="#10B981" stroke="#ECFDF5" stroke-width="1.5" />
			<circle cx="16" cy="16" r="3.2" fill="#ECFDF5" />
			<text x="16" y="18.5" text-anchor="middle" fill="#059669" font-family="system-ui, sans-serif" font-weight="900" font-size="8">₱</text>
		</svg>
	{:else if storeId === 'freelance'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#7C3AED" />
			<path d="M10 11 L6 16 L10 21 M22 11 L26 16 L22 21 M18 9 L14 23" fill="none" stroke="#F5F3FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
		</svg>
	{:else if storeId === 'bank'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#1E40AF" />
			<path d="M6 12 L16 6 L26 12 H6 Z M6 24 H26 M8 13 V23 M13 13 V23 M19 13 V23 M24 13 V23" fill="none" stroke="#DBEAFE" stroke-width="1.8" stroke-linejoin="round" />
		</svg>
	{:else if storeId === 'netflix'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#141414" />
			<path d="M9 7 H13 V25 H9 Z M19 7 H23 V25 H19 Z" fill="#B81D24" />
			<path d="M9 7 L23 25 H19 L9 7 Z" fill="#E50914" />
		</svg>
	{:else if storeId === 'spotify'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#121212" />
			<circle cx="16" cy="16" r="11" fill="#1DB954" />
			<path d="M9.5 13.5 C13 12 18.5 12.8 22.5 15 M10.5 16.5 C13.5 15.2 18 16 21 17.5 M11.5 19.5 C14.5 18.5 17.5 19 19.5 20.2" fill="none" stroke="#121212" stroke-width="1.8" stroke-linecap="round" />
		</svg>
	{:else if storeId === 'youtube'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#FFFFFF" stroke="#E2E8F0" stroke-width="1" />
			<rect x="4" y="8" width="24" height="16" rx="4.5" fill="#FF0000" />
			<polygon points="14,12 20,16 14,20" fill="#FFFFFF" />
		</svg>
	{:else if storeId === 'icloud'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0284C7" />
			<path d="M10 21 H22 A5 5 0 0 0 22 11 A6.5 6.5 0 0 0 10.5 13 A4 4 0 0 0 10 21 Z" fill="#FFFFFF" />
		</svg>
	{:else if storeId === 'meralco'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#F97316" />
			<path d="M18 6 L9.5 17.5 H15.5 L14 26 L22.5 14.5 H16.5 Z" fill="#FFF" stroke="#FFF" stroke-width="0.8" stroke-linejoin="round" />
		</svg>
	{:else if storeId === 'maynilad'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0369A1" />
			<path d="M16 7 C16 7 9 15 9 19 A7 7 0 0 0 23 19 C23 15 16 7 16 7 Z" fill="#38BDF8" stroke="#FFFFFF" stroke-width="1.2" />
		</svg>
	{:else if storeId === 'pldt'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#FDEAEA" />
			<path d="M16 6.5 L26 24.5 L6 24.5 Z" fill="none" stroke="#D2272A" stroke-width="3.2" stroke-linejoin="round" />
			<path d="M16 12.5 L21.2 22 L10.8 22 Z" fill="#D2272A" />
		</svg>
	{:else if storeId === 'smart'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#E6F7ED" />
			<path d="M16 6.5 L26 24.5 L6 24.5 Z" fill="none" stroke="#009A44" stroke-width="3.2" stroke-linejoin="round" />
			<circle cx="16" cy="18.5" r="2.6" fill="#009A44" />
		</svg>
	{:else if storeId === 'globe'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0047BA" />
			<circle cx="16" cy="16" r="9.5" fill="none" stroke="#FFFFFF" stroke-width="1.6" />
			<ellipse cx="16" cy="16" rx="4.5" ry="9.5" fill="none" stroke="#FFFFFF" stroke-width="1.3" />
			<line x1="6.5" y1="16" x2="25.5" y2="16" stroke="#FFFFFF" stroke-width="1.3" />
		</svg>
	{:else if storeId === 'gcash'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#007DFE" />
			<path d="M21 12.5 A6.5 6.5 0 1 0 22.2 18 H16.5" fill="none" stroke="#FFF" stroke-width="3" stroke-linecap="round" />
		</svg>
	{:else if storeId === 'laptop'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#1E293B" />
			<rect x="7" y="8" width="18" height="12" rx="2" fill="#38BDF8" stroke="#F8FAFC" stroke-width="1.6" />
			<line x1="5" y1="22.5" x2="27" y2="22.5" stroke="#F8FAFC" stroke-width="2" stroke-linecap="round" />
		</svg>
	{:else if storeId === 'phone'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#0F766E" />
			<rect x="10.5" y="6" width="11" height="20" rx="2.5" fill="#134E4A" stroke="#F8FAFC" stroke-width="1.6" />
			<rect x="12.5" y="8.5" width="7" height="12.5" rx="1" fill="#5EEAD4" />
			<line x1="14.5" y1="23.2" x2="17.5" y2="23.2" stroke="#F8FAFC" stroke-width="1.5" stroke-linecap="round" />
		</svg>
	{:else if storeId === 'computer'}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#312E81" />
			<rect x="6" y="7" width="20" height="13" rx="2" fill="#818CF8" stroke="#F8FAFC" stroke-width="1.6" />
			<path d="M16 20 V24 M11.5 24 H20.5" fill="none" stroke="#F8FAFC" stroke-width="1.8" stroke-linecap="round" />
		</svg>
	{:else}
		<svg viewBox="0 0 32 32" width={size} height={size}>
			<rect width="32" height="32" rx="8" fill="#EEF2F0" />
			<path d="M8 13 L10 8.5 H22 L24 13 M9 13 V23.5 H23 V13 M13.5 23.5 V17.5 H18.5 V23.5" fill="none" stroke="#46524C" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
		</svg>
	{/if}
</div>

<style>
	.store-logo {
		flex-shrink: 0;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		border-radius: 8px;
		overflow: hidden;
	}
</style>
