<script>
	// import Dice from '$lib/components/Dice.svelte';
	import * as anchor from '@coral-xyz/anchor';
	import { Connection, Keypair, PublicKey, Transaction, VersionedTransaction } from '@solana/web3.js';

	// const PROGRAM_ID = new anchor.web3.PublicKey('');
	// const DELEGATED_PROGRAM_ID = new anchor.web3.PublicKey('');

	// let diceValue = $state(1);
	let isRolling = $state(false);
	let isInitialized = $state(false);

	// let programRef = null;
	// let subscriptionIdRef = null;
	// let rollIntervalRef = null;

	// function clearRollInterval() {
	// 	if (rollIntervalRef) {
	// 		clearInterval(rollIntervalRef);
	// 		rollIntervalRef = null;
	// 	}
	// }

	async function handleRollDice() {
		if (isRolling || !isInitialized) return;

		// isRolling = true;

		// clearRollInterval();

		// if (programRef) {
		// 	try {
		// 		const tx = await programRef.methods.rollDice(Math.floor(Math.random() * 6) + 1).rpc();
		// 		console.log(`Dice rolled on-chain with tx: ${tx}`);

		// 		//TODO: do a toast
		// 	} catch (error) {
		// 		console.error(`Error rolling dice: ${error}`);

		// 		//TODO: do a toast
		// 		isRolling = false;
		// 		clearRollInterval();
		// 	}
		// }
	}
</script>

<div class="flex flex-col items-center justify-center flex-grow">
	<h1 class="text-3xl font-bold mb-8">Dice Roller</h1>
	<div class="mb-8">
		Dice goes here
		<!-- <Dice value={diceValue} isRolling={isRolling} onClick={handleRollDice} /> -->
	</div>
	<button
			onclick={handleRollDice}
			disabled={isRolling || !isInitialized}
			class="px-6 py-3 bg-primary text-primary-foreground rounded-lg font-medium shadow-md hover:bg-primary/90 disabled:opacity-50 transition-colors"
	>
		{isRolling ? "Rolling..." : !isInitialized ? "Initializing..." : "Roll Dice"}
	</button>
</div>