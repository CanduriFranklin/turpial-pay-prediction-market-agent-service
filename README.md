# Turpial Pay Prediction Market Agent Microservice (`turpial-pay-prediction-market-agent-service`)

> **Languages / Idiomas:** English (Canonical Engineering Spec) | Español | Português
> **Ecosystem Root:** `~/turpial-pay-ecosystem/` (Independent Polyrepo Microservice)

## General Description
Autonomous event-driven worker creating and updating binary hospitality fulfillment prediction markets (`tourism_prediction_markets`) from escrow and booking lifecycle events.

## Specific Purpose in Turpial Pay
Transforms verified Solana Devnet escrow orders and hospitality bookings into real-time binary fulfillment markets while maintaining strict agent isolation behind the user-facing chat layer.

## Core Technology & Runtime Boundaries
- **Blockchain:** Solana Devnet (`FVMk4PymBmbVQVXsHX12uqgSfNz41Rgmp8Ked13Ud29H`, Coco Wallet & Phantom non-custodial support)
- **Persistence:** PostgreSQL 18 (`172.25.208.1:5432`) + Redis (`:6379`) with idempotent inbox tracking (`inbox_processed_events`)
- **Event Backbone:** Apache Kafka `kafka_2.13-4.3.1` (`172.25.208.1:9092`) — Consumes `turpial.payments.intent.created`, `turpial.payments.executed.v1` | Produces prediction market lifecycle events
- **Observability:** OpenTelemetry (OTLP Traces `:4317/:4318`) -> Jaeger (`:16686`), Prometheus (`:9090`) & Grafana (`:3000`)
- **Configuration Policy:** Zero physical configuration files and zero hardcoded secrets. All runtime parameters are injected via validated process environment variables.

## Engineering Documentation Suite (`docs/architecture/`)
Every autonomous coding agent and engineer must read these 12 specifications before modifying code:
1. [MICROSERVICE_REQUIREMENTS_INFORMATION.md](./docs/architecture/MICROSERVICE_REQUIREMENTS_INFORMATION.md)
2. [SOLUTION_ARCHITECTURE.md](./docs/architecture/SOLUTION_ARCHITECTURE.md)
3. [MICROSERVICES_ENGINEERING.md](./docs/architecture/MICROSERVICES_ENGINEERING.md)
4. [DESIGN_PATTERNS.md](./docs/architecture/DESIGN_PATTERNS.md)
5. [PROFESSIONAL_SOFTWARE_DEVELOPMENT_RUST.md](./docs/architecture/PROFESSIONAL_SOFTWARE_DEVELOPMENT_RUST.md)
6. [SOLANA_BLOCKCHAIN_ENGINEERING.md](./docs/architecture/SOLANA_BLOCKCHAIN_ENGINEERING.md)
7. [DATABASE_ENGINEERING.md](./docs/architecture/DATABASE_ENGINEERING.md)
8. [INFRASTRUCTURE_ENGINEERING.md](./docs/architecture/INFRASTRUCTURE_ENGINEERING.md)
9. [DEVSECOPS_ENGINEERING.md](./docs/architecture/DEVSECOPS_ENGINEERING.md)
10. [CYBERSECURITY_AND_OWASP.md](./docs/architecture/CYBERSECURITY_AND_OWASP.md)
11. [OPENTELEMETRY_OBSERVABILITY.md](./docs/architecture/OPENTELEMETRY_OBSERVABILITY.md)
12. [DEPLOYMENT_AND_OPERATIONS.md](./docs/architecture/DEPLOYMENT_AND_OPERATIONS.md)

## Sibling Repositories in `turpial-pay-ecosystem`
- [`turpial-pay-capstone-contract`](../turpial-pay-capstone-contract/README.md) — Native Rust on-chain program on Solana Devnet (`FVMk4PymBmbVQVXsHX12uqgSfNz41Rgmp8Ked13Ud29H`)
- [`turpial-pay-payment-gateway-service`](../turpial-pay-payment-gateway-service/README.md) — Payment orchestration, PostgreSQL 18 outbox & Kafka producer
- [`turpial-pay-ai-risk-orchestrator-service`](../turpial-pay-ai-risk-orchestrator-service/README.md) — AI risk scoring (`ibm/granite-4-h-small`) & pre-signing advisory
- [`turpial-pay-wallet-webhook-bridge-service`](../turpial-pay-wallet-webhook-bridge-service/README.md) — Solana webhook indexer & Coco Wallet / Phantom bridge
- [`turpial-pay-prediction-market-agent-service`](../turpial-pay-prediction-market-agent-service/README.md) — Event-driven hospitality & escrow prediction market worker
- [`turpial-pay-prediction-settlement-agent-service`](../turpial-pay-prediction-settlement-agent-service/README.md) — Automated prediction market position resolution & payout worker
- [`turpial-pay-risk-report-agent-service`](../turpial-pay-risk-report-agent-service/README.md) — Quarantine & dispute audit report generator
- [`turpial-pay-web-client-app`](../turpial-pay-web-client-app/README.md) — Multilingual web UI (`ES` / `EN` / `PT`), Solana Pay QR & Assistant Hub
- [`turpial-pay-observability-and-load-testing`](../turpial-pay-observability-and-load-testing/README.md) — OpenTelemetry, Jaeger, Prometheus, Grafana & load tests
