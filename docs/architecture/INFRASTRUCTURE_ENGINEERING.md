# INFRASTRUCTURE_ENGINEERING — turpial-pay-prediction-market-agent-service

- **Component:** `turpial-pay-prediction-market-agent-service`
- **Runtime & Deployment:** Configured via process environment variables without physical config files; runs as an isolated unit within the workstation/container topology.

## 10 Target Ports Verification (`PS C:\kafka\kafka_2.13-4.3.1>`)
- `PostgreSQL` (`5432`) -> `UP` (PID `5332,5332`)
- `Redis` (`6379`) -> `UP` (PID `14904`)
- `Kafka-Broker` (`9092`) -> `UP` (PID `5944`)
- `Kafka-Ctrl` (`9093`) -> `UP` (PID `5944`)
- `Kafka-Host` (`9094`) -> `UP` (PID `5944`)
- `Jaeger-gRPC` (`4317`) -> `UP` (PID `13336`)
- `Jaeger-HTTP` (`4318`) -> `UP` (PID `13336`)
- `Jaeger-UI` (`16686`) -> `UP` (PID `13336`)
- `Prometheus` (`9090`) -> `UP` (PID `11116`)
- `Grafana` (`3000`) -> `UP` (PID `6236`)

## Infrastructure Expansion Path
As an expansion and scaling path, **Podman + Podman-compose + container + Kubernetes** will be used for containerization, multi-service composition, and cluster orchestration.
