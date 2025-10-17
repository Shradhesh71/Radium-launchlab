import * as anchor from "@coral-xyz/anchor";
import { PublicKey, SystemProgram, SYSVAR_RENT_PUBKEY } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, createMint } from "@solana/spl-token";
import BN from "bn.js";

describe("Raydium LaunchLab initializeV2 Integration", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MercleLabTask as anchor.Program;
  const wallet = provider.wallet as anchor.Wallet;

  // raydium LaunchLab programId (Devnet)
  const RAYDIUM_PROGRAM_ID = new PublicKey(
    "DRay6fNdQ5J82H7xV6uq2aV3mNrUZ1J4PgSKsWgptcm6"
  );

  const METADATA_PROGRAM_ID = new PublicKey(
    "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
  );

  // launchLab accounts (Devnet)
  const CONFIG = new PublicKey("7ZR4zD7PYfY2XxoG1Gxcy2EgEeGYrpxrwzPuwdUBssEt");
  const PLATFORM = new PublicKey("2Jx4KTDrVSdWNazuGpcA8n3ZLTRGGBDxAWhuKe2Xcj2a");

  // use wrapped SOL as quote mint (standard on raydium)
  const quoteMint = new PublicKey("So11111111111111111111111111111111111111112");
  const poolCounter = new BN(Math.floor(Date.now() / 1000));

  before(async () => {
    console.log("Program ID:", program.programId.toString());
    console.log("Wallet:", wallet.publicKey.toString());
    console.log("Raydium Program:", RAYDIUM_PROGRAM_ID.toString());
    console.log("Quote Mint (SOL):", quoteMint.toString());

    const balance = await provider.connection.getBalance(wallet.publicKey);
    console.log("Wallet balance:", balance / anchor.web3.LAMPORTS_PER_SOL, "SOL");
  });

  it("Creates LaunchLab token with PDA based approach", async () => {

    // derive user pool counter PDA
    const [userPoolCounter, userPoolCounterBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_pool_counter"), wallet.publicKey.toBuffer()],
      program.programId
    );
    console.log("User Pool Counter PDA:", userPoolCounter.toString(), "bump:", userPoolCounterBump);

    const poolCounter = new BN(Math.floor(Date.now() / 1000));
    const [baseMint, baseMintBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("base_mint"), poolCounter.toArrayLike(Buffer, "le", 8)],
      program.programId
    );
    console.log("Base Mint PDA:", baseMint.toString(), "bump:", baseMintBump);

    const [authority] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault_auth_seed")],
      RAYDIUM_PROGRAM_ID
    );
    console.log("Raydium authority:", authority.toString());

    const [pool] = PublicKey.findProgramAddressSync(
      [Buffer.from("pool"), baseMint.toBuffer(), quoteMint.toBuffer()],
      RAYDIUM_PROGRAM_ID
    );
    console.log("raydium pool:", pool.toString());

    const [vaultA] = PublicKey.findProgramAddressSync(
      [Buffer.from("pool_vault"), pool.toBuffer(), baseMint.toBuffer()],
      RAYDIUM_PROGRAM_ID
    );
    console.log("vaultA:", vaultA.toString());

    const [vaultB] = PublicKey.findProgramAddressSync(
      [Buffer.from("pool_vault"), pool.toBuffer(), quoteMint.toBuffer()],
      RAYDIUM_PROGRAM_ID
    );
    console.log("vaultB:", vaultB.toString());

    const [metadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        baseMint.toBuffer(),
      ],
      METADATA_PROGRAM_ID
    );

    const [eventAuthority] = PublicKey.findProgramAddressSync(
      [Buffer.from("__event_authority")],
      RAYDIUM_PROGRAM_ID
    );
    console.log("Event Authority:", eventAuthority.toString());

    // token metadata
    const tokenMetadata = {
      decimals: 6,
      name: "TestToken",
      symbol: "TEST",
      uri: "https://test.com/meta.json",
    };

    // bonding curve parameters 
    const bondingCurve = {
      index: 0,
      supply: new BN("1000000000000000"),           
      totalSellA: new BN("793100000000000"),        // amount available for sale
      totalFundRaisingB: new BN("85000000000"),     // target raise in quote token
      migrateType: 1,
    };

    // vesting configuration 
    const vestingConfig = {
      totalLockedAmount: new BN(0),                 // No locked amount
      cliffPeriod: new BN(0),                        // No cliff
      unlockPeriod: new BN(0),                 
      cpmmCreatorFeeOn: 1,                           // Creator fee enabled
    };

    try {
      // compute budget and heap size to handle the CPI and string deserialization
      const computeBudget = anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({
        units: 400_000, 
      });
      
      const heapRequest = anchor.web3.ComputeBudgetProgram.requestHeapFrame({
        bytes: 256 * 1024, 
      });

      const tx = await program.methods
        .initializeLaunchpad(
          poolCounter,
          baseMintBump,
          tokenMetadata,
          bondingCurve,
          vestingConfig
        )
        .accounts({
          payer: wallet.publicKey,
          user: wallet.publicKey,
          userPoolCounter,
          baseMint,
          quoteMint,
          config: CONFIG,
          platform: PLATFORM,
          raydiumProgram: RAYDIUM_PROGRAM_ID,
          authority,
          pool,
          vaultA,
          vaultB,
          metadata,
          eventAuthority,
          tokenProgram: TOKEN_PROGRAM_ID,
          metadataProgram: METADATA_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .preInstructions([computeBudget, heapRequest])
        .rpc({ skipPreflight: false });

      console.log("\nSUCCESS! launchLab created via CPI");
      console.log("explorer link:", `https://explorer.solana.com/tx/${tx}?cluster=devnet`);
      console.log("Base mint (token):", baseMint.toString());
      console.log("pool:", pool.toString());

      try {
        const counterAccount = await program.account.userPoolCounter.fetch(userPoolCounter);
        console.log("\nUser pool counter:");
        console.log("  user:", counterAccount.user.toString());
        console.log("  pool count:", counterAccount.poolCount.toString());
      } catch (e) {
        console.log("not fetch pool counter:", e);
      }

    } catch (error) {
      console.error("\nerror creating LaunchLab token:");
      console.error(error);
      if (error.logs) {
        console.log("\nprogram logs:");
        error.logs.forEach((log: string) => console.log(log));
      }
      throw error;
    }
  });
});
