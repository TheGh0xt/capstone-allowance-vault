import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CapstoneAllowanceVault } from "../target/types/capstone_allowance_vault";
import { expect } from "chai";
import { PublicKey, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";

describe("capstone-allowance-vault", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace
    .CapstoneAllowanceVault as Program<CapstoneAllowanceVault>;
  const provider = anchor.getProvider();
  const owner = (provider.wallet as anchor.Wallet).payer;
  const spender = anchor.web3.Keypair.generate();

  const [vaultPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), owner.publicKey.toBuffer()],
    program.programId,
  );

  const [allowancePDA] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("allowance"),
      owner.publicKey.toBuffer(),
      spender.publicKey.toBuffer(),
    ],
    program.programId,
  );

  it("Initializes the vault", async () => {
    await program.methods
      .initializeVault()
      .accounts({
        owner: owner.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const vaultAccount = await program.account.vault.fetch(vaultPDA);
    expect(vaultAccount.owner.toBase58()).to.equal(owner.publicKey.toBase58());
  });

  it("Funds the vault", async () => {
    const amount = new anchor.BN(2 * LAMPORTS_PER_SOL);
    await program.methods
      .fundVault(amount)
      .accounts({
        owner: owner.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const vaultBalance = await provider.connection.getBalance(vaultPDA);
    expect(vaultBalance).to.be.at.least(amount.toNumber());
  });

  it("Creates a fixed allowance", async () => {
    const maxAmount = new anchor.BN(1 * LAMPORTS_PER_SOL);
    await program.methods
      .createAllowance(maxAmount, null, null, null, null)
      .accounts({
        owner: owner.publicKey,
        spender: spender.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const allowanceAccount = await program.account.allowance.fetch(
      allowancePDA,
    );
    expect(allowanceAccount.maxAmount.toString()).to.equal(
      maxAmount.toString(),
    );
    expect(allowanceAccount.spender.toBase58()).to.equal(
      spender.publicKey.toBase58(),
    );
  });

  it("Spender withdraws funds", async () => {
    const withdrawAmount = new anchor.BN(0.5 * LAMPORTS_PER_SOL);
    const initialSpenderBalance = await provider.connection.getBalance(
      spender.publicKey,
    );

    await program.methods
      .withdraw(withdrawAmount)
      .accounts({
        spender: spender.publicKey,
        owner: owner.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([spender])
      .rpc();

    const finalSpenderBalance = await provider.connection.getBalance(
      spender.publicKey,
    );
    expect(finalSpenderBalance - initialSpenderBalance).to.equal(
      withdrawAmount.toNumber(),
    );

    const allowanceAccount = await program.account.allowance.fetch(
      allowancePDA,
    );
    expect(allowanceAccount.withdrawn.toString()).to.equal(
      withdrawAmount.toString(),
    );
  });

  it("Fails when withdrawing over allowance", async () => {
    const withdrawAmount = new anchor.BN(100 * LAMPORTS_PER_SOL);
    try {
      await program.methods
        .withdraw(withdrawAmount)
        .accounts({
          spender: spender.publicKey,
          owner: owner.publicKey,
        })
        .signers([spender])
        .rpc();
      expect.fail("Should have failed with ExceededAllowance");
    } catch (e: any) {
      expect(e.error.errorCode.code).to.equal("ExceededAllowance");
    }
  });

  it("Enforces per-withdraw limits", async () => {
    const maxAmount = new anchor.BN(5 * LAMPORTS_PER_SOL);
    const perWithdrawLimit = new anchor.BN(0.1 * LAMPORTS_PER_SOL);

    await program.methods
      .createAllowance(maxAmount, null, perWithdrawLimit, null, null)
      .accounts({
        owner: owner.publicKey,
        spender: spender.publicKey,
      })
      .rpc();

    try {
      await program.methods
        .withdraw(new anchor.BN(0.2 * LAMPORTS_PER_SOL))
        .accounts({
          spender: spender.publicKey,
          owner: owner.publicKey,
        })
        .signers([spender])
        .rpc();
      expect.fail("Should have failed with ExceededPerWithdrawLimit");
    } catch (e: any) {
      expect(e.error.errorCode.code).to.equal("ExceededPerWithdrawLimit");
    }
  });

  it("Enforces expiry constraints", async () => {
    const maxAmount = new anchor.BN(1 * LAMPORTS_PER_SOL);
    const now = Math.floor(Date.now() / 1000);
    const expiry = new anchor.BN(now - 10); // 10 seconds ago

    await program.methods
      .createAllowance(maxAmount, expiry, null, null, null)
      .accounts({
        owner: owner.publicKey,
        spender: spender.publicKey,
      })
      .rpc();

    try {
      await program.methods
        .withdraw(new anchor.BN(0.1 * LAMPORTS_PER_SOL))
        .accounts({
          spender: spender.publicKey,
          owner: owner.publicKey,
        })
        .signers([spender])
        .rpc();
      expect.fail("Should have failed with AllowanceExpired");
    } catch (e: any) {
      expect(e.error.errorCode.code).to.equal("AllowanceExpired");
    }
  });

  it("Enforces time-decay periodic budgets", async () => {
    const maxAmount = new anchor.BN(10 * LAMPORTS_PER_SOL);
    const maxPerPeriod = new anchor.BN(0.1 * LAMPORTS_PER_SOL);
    const periodSeconds = new anchor.BN(3);

    await program.methods
      .createAllowance(maxAmount, null, null, maxPerPeriod, periodSeconds)
      .accounts({
        owner: owner.publicKey,
        spender: spender.publicKey,
      })
      .rpc();

    // 1st withdraw - OK
    await program.methods
      .withdraw(new anchor.BN(0.1 * LAMPORTS_PER_SOL))
      .accounts({ spender: spender.publicKey, owner: owner.publicKey })
      .signers([spender])
      .rpc();

    // 2nd withdraw - Should Fail (period not reset)
    try {
      await program.methods
        .withdraw(new anchor.BN(0.01 * LAMPORTS_PER_SOL))
        .accounts({ spender: spender.publicKey, owner: owner.publicKey })
        .signers([spender])
        .rpc();
      expect.fail("Should have failed with ExceededAllowance (periodic)");
    } catch (e: any) {
      expect(e.error.errorCode.code).to.equal("ExceededAllowance");
    }

    console.log("Waiting for period reset (3.5s)...");
    await new Promise((r) => setTimeout(r, 3500));

    // 3rd withdraw - OK after reset
    await program.methods
      .withdraw(new anchor.BN(0.1 * LAMPORTS_PER_SOL))
      .accounts({ spender: spender.publicKey, owner: owner.publicKey })
      .signers([spender])
      .rpc();
  });

  it("Revokes and closes allowance", async () => {
    await program.methods
      .revokeAllowance()
      .accounts({
        owner: owner.publicKey,
        spender: spender.publicKey,
      })
      .rpc();

    try {
      await program.account.allowance.fetch(allowancePDA);
      expect.fail("Account should be closed");
    } catch (e: any) {
      expect(e.message).to.contain("Account does not exist");
    }
  });

  it("Owner can withdraw vault funds", async () => {
    const withdrawAmount = new anchor.BN(0.1 * LAMPORTS_PER_SOL);
    const vaultBalanceBefore = await provider.connection.getBalance(vaultPDA);

    await program.methods
      .ownerWithdraw(withdrawAmount)
      .accounts({
        owner: owner.publicKey,
      })
      .rpc();

    const vaultBalanceAfter = await provider.connection.getBalance(vaultPDA);
    expect(vaultBalanceBefore - vaultBalanceAfter).to.equal(
      withdrawAmount.toNumber(),
    );
  });
});
