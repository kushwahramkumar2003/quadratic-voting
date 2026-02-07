import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { QuadraticVoting } from "../target/types/quadratic_voting";

describe("quadratic-voting", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const program = anchor.workspace.quadraticVoting as Program<QuadraticVoting>;
  const provider = anchor.getProvider() as anchor.AnchorProvider;

  const pollName = `Assignment 1 Poll ${Date.now()}`;
  const optionCount = 3;

  const [pollPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("poll"),
      provider.wallet.publicKey.toBuffer(),
      Buffer.from(pollName),
    ],
    program.programId
  );

  const [voterPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("voter"),
      pollPda.toBuffer(),
      provider.wallet.publicKey.toBuffer(),
    ],
    program.programId
  );

  it("initializes poll and registers voter", async () => {
    await program.methods
      .initializePoll(pollName, optionCount)
      .accounts({
        authority: provider.wallet.publicKey,
        poll: pollPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    await program.methods
      .registerVoter(new anchor.BN(10))
      .accounts({
        owner: provider.wallet.publicKey,
        poll: pollPda,
        voter: voterPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const poll = await program.account.poll.fetch(pollPda);
    const voter = await program.account.voter.fetch(voterPda);

    assert.equal(poll.name, pollName);
    assert.equal(poll.optionCount, optionCount);
    assert.equal(poll.votes[0].toNumber(), 0);
    assert.equal(voter.remainingCredits.toNumber(), 10);
    assert.equal(voter.spentCredits.toNumber(), 0);
    assert.equal(voter.votesPerOption[0], 0);
  });

  it("casts votes using quadratic cost", async () => {
    await program.methods
      .castVote(0, 2) // cost: 2^2 - 0^2 = 4
      .accounts({
        owner: provider.wallet.publicKey,
        poll: pollPda,
        voter: voterPda,
      })
      .rpc();

    await program.methods
      .castVote(0, 1) // incremental cost: 3^2 - 2^2 = 5
      .accounts({
        owner: provider.wallet.publicKey,
        poll: pollPda,
        voter: voterPda,
      })
      .rpc();

    const poll = await program.account.poll.fetch(pollPda);
    const voter = await program.account.voter.fetch(voterPda);

    assert.equal(poll.votes[0].toNumber(), 3);
    assert.equal(voter.votesPerOption[0], 3);
    assert.equal(voter.spentCredits.toNumber(), 9);
    assert.equal(voter.remainingCredits.toNumber(), 1);
  });

  it("rejects vote when credits are insufficient", async () => {
    try {
      await program.methods
        .castVote(0, 1) // would cost: 4^2 - 3^2 = 7 with only 1 remaining
        .accounts({
          owner: provider.wallet.publicKey,
          poll: pollPda,
          voter: voterPda,
        })
        .rpc();
      assert.fail("expected transaction to fail");
    } catch (e) {
      const message = `${e}`;
      assert.include(message, "InsufficientCredits");
    }
  });

  it("rejects vote for invalid option index", async () => {
    try {
      await program.methods
        .castVote(9, 1)
        .accounts({
          owner: provider.wallet.publicKey,
          poll: pollPda,
          voter: voterPda,
        })
        .rpc();
      assert.fail("expected transaction to fail");
    } catch (e) {
      const message = `${e}`;
      assert.include(message, "OptionOutOfBounds");
    }
  });
});
