import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { EphemeralVault } from "../target/types/ephemeral_vault";
import { expect } from "chai";

describe("ephemeral-vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.EphemeralVault as Program<EphemeralVault>;
  const parentWallet = provider.wallet;

  it("Creates an ephemeral vault", async () => {
    const [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), parentWallet.publicKey.toBuffer()],
      program.programId
    );

    const sessionDuration = new anchor.BN(3600);
    const approvedAmount = new anchor.BN(1000000000);
    const spendingLimit = new anchor.BN(500000000);

    await program.methods
      .createEphemeralVault(sessionDuration, approvedAmount, spendingLimit)
      .accounts({
        parent: parentWallet.publicKey,
        vault: vaultPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const vaultAccount = await program.account.ephemeralVault.fetch(vaultPda);
    expect(vaultAccount.parentWallet.toString()).to.equal(
      parentWallet.publicKey.toString()
    );
    expect(vaultAccount.isActive).to.be.true;
  });

  it("Approves delegation", async () => {
    const ephemeralKeypair = anchor.web3.Keypair.generate();
    
    const [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), parentWallet.publicKey.toBuffer()],
      program.programId
    );

    const [delegationPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("delegation"), vaultPda.toBuffer()],
      program.programId
    );

    await program.methods
      .approveDelegate(ephemeralKeypair.publicKey)
      .accounts({
        parent: parentWallet.publicKey,
        vault: vaultPda,
        delegation: delegationPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const vaultAccount = await program.account.ephemeralVault.fetch(vaultPda);
    expect(vaultAccount.isDelegated).to.be.true;
    expect(vaultAccount.ephemeralWallet.toString()).to.equal(
      ephemeralKeypair.publicKey.toString()
    );
  });

  it("Auto deposits for trade", async () => {
    const [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), parentWallet.publicKey.toBuffer()],
      program.programId
    );

    const depositAmount = new anchor.BN(10000000);

    await program.methods
      .autoDepositForTrade(depositAmount)
      .accounts({
        parent: parentWallet.publicKey,
        vault: vaultPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const vaultAccount = await program.account.ephemeralVault.fetch(vaultPda);
    expect(vaultAccount.totalDeposited.toNumber()).to.be.greaterThan(0);
  });

  it("Revokes access", async () => {
    const [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), parentWallet.publicKey.toBuffer()],
      program.programId
    );

    const [delegationPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("delegation"), vaultPda.toBuffer()],
      program.programId
    );

    await program.methods
      .revokeAccess()
      .accounts({
        parent: parentWallet.publicKey,
        vault: vaultPda,
        delegation: delegationPda,
      })
      .rpc();

    const vaultAccount = await program.account.ephemeralVault.fetch(vaultPda);
    expect(vaultAccount.isActive).to.be.false;
  });
});
