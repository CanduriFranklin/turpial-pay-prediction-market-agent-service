# SOLANA_BLOCKCHAIN_ENGINEERING — turpial-pay-prediction-market-agent-service

- **Component:** `turpial-pay-prediction-market-agent-service`
- **Blockchain Boundary:** Async agent loop + PostgreSQL / Kafka event boundary
- **Security Rule:** Never store or expose end-user private keys in off-chain components; enforce human-in-the-loop signing.
