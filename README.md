# EduBounty DApp

**EduBounty DApp** - Decentralized Campus Micro-Freelance & Bounty Marketplace

## Project Description

EduBounty DApp is a decentralized smart contract solution built on the Stellar blockchain using the Soroban SDK. Designed specifically for university ecosystems and small communities, it provides a secure, trustless **escrow-backed marketplace** where users can post micro-tasks (bounties) and students can complete them for token rewards.

By eliminating centralized middle-men and traditional payment gateways, EduBounty ensures that funds are securely locked in a smart contract at the moment a task is created. The funds are automatically disbursed to the worker only when the task creator verifies and approves the submitted proof of work. This leverages the speed, transparency, and ultra-low transaction costs of the Stellar network to foster peer-to-peer collaboration on campus.

## Project Vision

Our vision is to empower student gig economies and peer collaboration by:

* **Securing Trustless Payments**: Utilizing smart contracts as automated escrow agents, ensuring that students always get paid for verified work and creators never lose money to incomplete tasks.
* **Fostering Campus Skill Sharing**: Creating a frictionless internal economy where students can monetize their technical skills (e.g., coding, translation, formatting) directly within their peer network.
* **Promoting Practical Web3 Adoption**: Bringing blockchain technology down to earth with a highly practical, day-to-day use case that students can use immediately.
* **Ensuring Transparent Operations**: Making all task statuses, historical payouts, and submissions fully public and verifiable on the ledger to prevent fraud.

We envision a campus ecosystem where financial and academic collaborations are seamless, secure, and driven by sovereign code rather than institutional overhead.

## Key Features

### 1. **Escrow-Backed Bounty Creation**

* Creators can post a task with a title and lock a specific amount of Stellar-based tokens (e.g., XLM or USDC).
* Tokens are held securely by the smart contract's instance storage, preventing the creator from backing out mid-project.
* Automated unique ID generation for precise tracking.

### 2. **Transparent Marketplace Listings**

* Fetch all available, active, and completed bounties in a single contract call (`get_bounties`).
* Structured data models allow frontend applications to easily sort open tasks from filled ones.
* Real-time updates based directly on the global blockchain state.

### 3. **Secure Claim & Assignment System**

* Eligible students can claim an open bounty, updating its state to `InProgress`.
* Prevents multiple users from conflicting over the same assignment by locking the task to a specific `hunter` address.
* Uses Soroban’s cryptographic `require_auth()` to ensure only the designated hunter can interact with the active assignment.

### 4. **Cryptographic Proof Submission**

* Once the task is complete, the hunter uploads a cryptographic proof (e.g., a GitHub commit link, a document hash, or a cloud drive URL).
* The state safely transitions to `Submitted`, notifying the creator that the work is ready for review.

### 5. **Instant Automated Settlement**

* Upon successful review, the creator invokes the approval function.
* The smart contract automatically transfers the locked escrow tokens directly from the contract balance to the student's Stellar wallet.
* Irreversible, secure, and completed in seconds at a fraction of a cent in gas fees.

## Contract Details

* **Contract Address**: CCEG7MISYQZPNRNWWDA3S6U6XQ3BFXEUW2XU2SWTDM4HM5GJOIM3R3A2

## Future Scope

### Short-Term Enhancements

1. **Tagging & Categorization**: Add skill-based tags (e.g., `#Rust`, `#UI-Design`, `#Translation`) to filter bounties easily.
2. **Deadline Management (Time-locks)**: Implement block-time constraints so a task automatically unlocks and returns to the market if a hunter fails to submit proof within a set timeframe.
3. **Multi-Token Support**: Enable creators to fund bounties with any customized or community-specific Soroban token.

### Medium-Term Development

4. **Decentralized Dispute Resolution**: Introduce an arbitration system where a pool of trusted campus moderators can vote to release or refund escrowed funds if a conflict arises.
5. **Rating & Reputation Protocol**: Build an on-chain reputation score for both creators and hunters based on successful completions and approval rates.
6. **Multi-Sig Team Bounties**: Allow complex tasks to be funded or completed by groups using multi-signature address mechanics.

### Long-Term Vision

7. **Decentralized Identity (DID) Integration**: Connect with official student ID networks to securely verify campus enrollment without compromising underlying personal privacy.
8. **DAO Governance**: Hand over community guidelines, moderator elections, and platform fee distributions to a student-led decentralized autonomous organization.
9. **Decentralized UI Hosting**: Fully host the dApp frontend on IPFS or Fleek to make the marketplace entirely censorship-resistant and community-owned.

---

## Technical Requirements

* **Soroban SDK** (v20+ architecture)
* **Rust Programming Language** (stable toolchain)
* **Stellar Testnet / Futurenet Environment**

## Getting Started

Deploy the smart contract to Stellar's Soroban network and interact with it using the 5 primary pipeline functions:

* `get_bounties(env)` — View the entire list of campus tasks and their active statuses.
* `create_bounty(env, creator, token_address, amount, title)` — Post a task and lock the reward tokens inside the contract.
* `claim_bounty(env, hunter, id)` — Formally reserve an open task as a student worker.
* `submit_proof(env, hunter, id, proof)` — Turn in completed work by appending a proof string.
* `approve_bounty(env, creator, token_address, id)` — Release the escrowed payment directly to the student.

---

**EduBounty DApp** — Securing and Empowering Student Micro-Freelancing on Stellar