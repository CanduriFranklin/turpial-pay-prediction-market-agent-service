# Turpial Pay — Conditional Crypto Escrow, Prediction & Settlement Agents on Solana

**Live Frontend (Vercel):** [https://turpial-pay-web-client-app.vercel.app/](https://turpial-pay-web-client-app.vercel.app/)

> **Container Workspace Notice:** `~/turpial-pay-ecosystem` is a local container directory housing **11 independent repositories** (**10** backend/contract/observability components + **1** web frontend application), excluding operational directories such as `data` or `storage`. Each repository maintains its own bounded context, `README.md`, `docs/architecture/` suite, GPG-signed commits, and non-commercial/non-modification/non-refactoring license (`LICENSE`, `LICENSE_TURPIAL_PAY.md`, `LICENSE.asc`, `CRYPTOGRAPHIC_FINGERPRINT.txt`).

---

## 1. Hackathon Context: Existing Project Extended with New Capabilities

**Turpial Pay** is an **existing project** extended with dedicated capabilities for the **Solana Perps and Prediction Markets** track:

- **New Crypto Escrow & Conditional Hold Module:** Locks crypto funds in escrow until agreed conditions and conformity checks are satisfied.
- **New Prediction & Settlement Agents:** Adds autonomous agent services for prediction market workflows (`turpial-pay-prediction-market-agent-service`) and prediction outcome settlement (`turpial-pay-prediction-settlement-agent-service`), working alongside risk orchestration, risk reporting, payment gateway, POS tickets, wallet/webhook bridge, B2B procurement, observability, and the web client.
- **Why Solana:** Fast finality, low transaction costs, and deterministic account state on **Solana Devnet** make conditional crypto escrow, prediction markets, and settlement flows practical for real users and verifiable end-to-end demos.

---

## 2. Long Description

Digital payments, retail commerce, tourism operations, B2B workflows, and prediction/trading platforms face persistent trust and security risks: premature fund release exposes buyers and participants to scams, unfulfilled conditions, or disputes, while unverified settlements expose counterparties to fraud, identity spoofing/plagiarism, cybercrime, money laundering, and ambiguous payment records.

**Turpial Pay** builds on an existing payment foundation—and adds a **crypto escrow retention module** plus **new prediction and settlement agents**—to make every transaction conditional, auditable, and protected from end to end. Funds stay held in escrow until conditions are met, transactions are analyzed in real time, **payment vouchers** capture metadata and verifiable transaction references, **dual-PIN conformity validation** gates fund release, a **conversational customer assistance agent** supports users, and **QR codes** streamline wallet and device configuration.

To stop scams, identity plagiarism/spoofing, cybercrime, and money laundering before funds move, payment enablement requires account customization with **PDF documents**, a **country residency document**, and a **live photograph captured directly from the camera**. Any **expired document** is automatically rejected and blocks registration and transactions, while respecting **national and international data protection and data residency** obligations.

---

## 3. Specific Description

- **Existing Foundation + New Hackathon Additions:** Extends an existing Turpial Pay platform with **conditional crypto escrow retention** until conditions are met and **new prediction market and settlement agents**.
- **Escrow Account & Conditional Crypto Hold:** Retains crypto funds in escrow until predefined transaction conditions and compliance checks are satisfied.
- **Real-Time Transaction Analysis:** Evaluates transaction signals, operational risk indicators, and event streams in real time to detect anomalies and protect transaction integrity.
- **Payment Voucher with Metadata & References:** Emits structured payment vouchers with transaction metadata, timestamps, status details, and verifiable transaction references.
- **Dual-PIN Conformity Validation:** Requires verification and conformity confirmation via **dual PIN** before releasing held funds.
- **Conversational Customer Assistance Agent:** Provides interactive guidance for transaction status, vouchers, QR wallet/device pairing, and account support.
- **QR Wallet & Device Configuration:** Enables guided wallet and device setup via **QR code**.
- **Strict Account Customization, Live Camera Capture & Expiration Enforcement:**
  - Payment enablement requires account customization with **PDF documents**, a **country residency document**, and a **live photograph taken directly from the camera**.
  - **Expired Document Rejection:** Any **expired document** is not approved and prevents registration or executing transactions.
- **National & International Data Protection and Data Residency:** Enforces data protection and data residency alignment across jurisdictions while mitigating scams, identity plagiarism/spoofing, cybercrime, and money laundering.
- **11 Independent Repositories & Hybrid Cloud/Local Pipeline with Vercel + Cloudflare:**
  - Comprises **10** backend/contract/observability components and **1** frontend (**11 independent repositories**), built and deployed locally.
  - The **frontend** is deployed on **Vercel** at [https://turpial-pay-web-client-app.vercel.app/](https://turpial-pay-web-client-app.vercel.app/) (or a similar cloud host) and connected over a **Cloudflare** tunnel/pipe to the local backend environment for hybrid end-to-end testing.
  - **Dynamic Port Change on Restart:** Whenever the local server or **Cloudflare** tunnel/pipe restarts, the exposed port or forwarded endpoint can change; always re-verify active ports/URLs and update runtime environment variables before running end-to-end tests.

---

## 4. Objectives

### General Objective
- **Deliver** a secure, auditable, and conditional crypto payment, escrow, and prediction/settlement platform on **Solana Devnet** combining real-time transaction analysis, dual-PIN conformity release, strict live-camera/PDF/residency identity checks with zero tolerance for expired documents, national/international data protection and data residency compliance, and **Hexagonal + DDD + DevSecOps + Cybersecurity** engineering.

### Specific Objectives
- **Retain** crypto funds in escrow until predefined conditions are satisfied.
- **Analyze** transactions in real time to deter scams, identity plagiarism/spoofing, cybercrime, and money laundering.
- **Issue** payment vouchers with structured metadata and verifiable transaction references.
- **Validate** party conformity via **dual PIN** prior to releasing funds.
- **Assist** customers through a conversational agent across key operational workflows.
- **Configure** and pair wallets and devices quickly via **QR codes**.
- **Require** **PDF documents**, a **country residency document**, and a **live camera photo** before enabling payments.
- **Reject** expired documents automatically so expired credentials cannot register or transact.
- **Comply** with national and international data protection and data residency requirements.
- **Operate** a hybrid setup (**Vercel** public frontend at [https://turpial-pay-web-client-app.vercel.app/](https://turpial-pay-web-client-app.vercel.app/) + **Cloudflare** tunnel/pipe to local **vanilla Rust** and **PostgreSQL 18** services, accounting for dynamic port changes on server or tunnel restarts) with a clear path to **Podman + Podman-compose + container + Kubernetes**.

---

## 5. Architecture, Engineering Pillars & Design Patterns

Turpial Pay is engineered around **Hexagonal Architecture**, **Domain-Driven Design (DDD)**, **DevSecOps Engineering**, and **Cybersecurity Engineering**:

1. **Hexagonal Architecture (Ports & Adapters):** Isolates core domain and application rules from inbound/outbound adapters (HTTP/API, event streams, **PostgreSQL 18**, **Solana Devnet** RPC, wallets, and UI).
2. **Domain-Driven Design (DDD):** Separates bounded contexts across independent repositories—including conditional crypto escrow retention, payment gateway, POS tickets, wallet/webhook bridge, B2B procurement, AI risk orchestration, risk reporting, **new prediction market and settlement agents**, observability/load testing, and the web client—without shared cross-service database tables.
3. **DevSecOps Engineering:** Enforces GPG-signed commits, `SHA-256` integrity checks, zero physical config files in source trees (runtime environment variable validation), reproducible builds, and containerized expansion via **Podman + Podman-compose + container + Kubernetes**.
4. **Cybersecurity Engineering:** Enforces live camera capture, PDF/residency checks, automatic expired-document rejection (blocking registration and transactions), dual-PIN conformity release, cryptographic envelopes, least privilege, and national/international data protection and data residency controls against scams, identity plagiarism, cybercrime, and money laundering.
5. **Conditional Escrow & Dual-PIN State Machine:** Governs fund lock, condition fulfillment, dual-PIN conformity approval, fund release, and voucher generation.
6. **Event-Driven & Anti-Corruption Layer Patterns:** Decouples asynchronous agent/risk/settlement flows and isolates **Phantom** (or compatible wallets), **Solana Devnet** programs, **Vercel** hosting, and **Cloudflare** tunnel endpoints behind explicit interfaces.

---

## 6. Prerequisites, Wallets, Devnet & IDEs

- **Live Vercel Frontend:** [https://turpial-pay-web-client-app.vercel.app/](https://turpial-pay-web-client-app.vercel.app/) (or a similar cloud frontend host).
- **Solana Devnet & Wallet:** Enrolled/configured for **Solana Devnet** with **Phantom** (or a compatible Solana wallet) and Devnet test funds.
- **Vanilla Rust & PostgreSQL 18:** **Vanilla / pure Rust** (`rustc` / `cargo`, `solana-program`, `borsh`) and **PostgreSQL 18** running locally.
- **Cloudflare Tunnel / Pipe:** Used to bridge the local backend services to the hybrid test environment (re-check ports/URLs after server or tunnel restarts).
- **Container & Cluster Expansion:** **Podman**, **Podman-compose**, containers, and **Kubernetes** for expanded deployments.
- **Supported IDEs:** Compatible with **IntelliJ IDEA**, **Visual Studio Code**, and **Visual Studio**.

---

## 7. How to Clone & Run End-to-End

### Clone the 11 Independent Repositories

```bash
mkdir -p "$HOME/turpial-pay-ecosystem"
cd "$HOME/turpial-pay-ecosystem"

REPOS=(
  "turpial-pay-capstone-contract"
  "turpial-pay-payment-gateway-service"
  "turpial-pay-pos-ticket-service"
  "turpial-pay-wallet-webhook-bridge-service"
  "turpial-pay-procurement-b2b-service"
  "turpial-pay-ai-risk-orchestrator-service"
  "turpial-pay-risk-report-agent-service"
  "turpial-pay-prediction-market-agent-service"
  "turpial-pay-prediction-settlement-agent-service"
  "turpial-pay-observability-and-load-testing"
  "turpial-pay-web-client-app"
)

for repo in "${REPOS[@]}"; do
  git clone "https://github.com/CanduriFranklin/${repo}.git"
done
Start Local Infrastructure, Vanilla Rust Services & Hybrid Cloudflare + Vercel Flow
Check local PostgreSQL 18 and active ports (re-verify after any local server or Cloudflare tunnel restart because the exposed port/endpoint can change):

```bash
pg_isready -h localhost -p 5432
```
Build and test the vanilla Rust contract, services, and new prediction/settlement agents:

```bash
cargo check --workspace
cargo test
```
Run the hybrid end-to-end demo:

Open the deployed frontend on Vercel at https://turpial-pay-web-client-app.vercel.app/ (or deploy turpial-pay-web-client-app to Vercel / a similar platform).

Start your Cloudflare tunnel/pipe to connect the local backend services to the hybrid test flow, verify the active port/URL (updating runtime environment variables whenever the server or Cloudflare tunnel restarts), connect Phantom (or a compatible wallet) on Solana Devnet, and test conditional crypto escrow lock, real-time transaction analysis, dual-PIN conformity release, voucher generation, and prediction/settlement agent flows end to end.

---

## 8. Market Impact

- **Stronger Trust & Fraud Prevention:** Combines conditional crypto escrow, real-time transaction analysis, dual-PIN release conformity, live-camera/PDF/residency checks, automatic expired-document rejection, DevSecOps, and Cybersecurity engineering to combat scams, identity plagiarism/spoofing, cybercrime, and money laundering.

- **Clearer Value for Users, Judges & Recruiters:** Shows how an existing payment architecture extends cleanly with conditional crypto escrow and prediction/settlement agents on Solana Devnet, backed by Hexagonal Architecture + DDD + DevSecOps + Cybersecurity, vanilla Rust, PostgreSQL 18, Vercel (https://turpial-pay-web-client-app.vercel.app/) + Cloudflare hybrid testing, and Podman + Podman-compose + container + Kubernetes scalability while honoring national and international data protection and data residency.

```
