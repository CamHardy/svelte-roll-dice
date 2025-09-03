<script>
	import '../app.css';
	import favicon from '$lib/assets/favicon.svg';
	import { onMount } from 'svelte';
	import WalletConnectButton from '$lib/components/WalletConnectButton.svelte';
	import { provideWallet, mountWallet } from '$lib/context.js';
	
	let { children } = $props();

	provideWallet();

	onMount(() => {
		mountWallet('https://rpc.magicblock.app/devnet');
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>Svelte Roll Dice</title>
	<meta name="description" content="Svelte Roll Dice on Solana" />
</svelte:head>

<div class="flex flex-col min-h-screen bg-gray-100">
	<div class="absolute top-4 right-4 z-10">
		<WalletConnectButton/>
	</div>
	{@render children?.()}
</div>
