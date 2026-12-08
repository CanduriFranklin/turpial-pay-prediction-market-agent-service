use chrono::Utc;
use rdkafka::{
    config::ClientConfig,
    consumer::{CommitMode, Consumer, StreamConsumer},
    message::{Header, OwnedHeaders},
    producer::{FutureProducer, FutureRecord},
    Message,
};
use reqwest::Client;
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;
use tracing::{error, info, warn};
use uuid::Uuid;

const AGENT_ID: &str = "agt-pred-mkt-001";
const AGENT_TAG: &str = "TURPIAL_PREDICTION_MARKET_AGENT_V1";
const MAX_DEMO_STAKE_LAMPORTS: i64 = 50_000_000_000;

struct MarketAgentConfig {
    database_url: String,
    kafka_brokers: String,
    in_topics: Vec<String>,
    out_topic: String,
    group_id: String,
    ibm_api_key: Option<String>,
    watsonx_project_id: Option<String>,
    watsonx_url: String,
    watsonx_model_id: String,
}

impl MarketAgentConfig {
    fn from_env() -> Self {
        let h = std::env::var("WIN_HOST").unwrap_or_else(|_| "172.25.208.1".to_string());
        Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| format!("postgres://postgres:Enginer012%25@{}:5432/turpial_pay", h)),
            kafka_brokers: std::env::var("KAFKA_BROKERS")
                .unwrap_or_else(|_| format!("{}:9094", h)),
            in_topics: vec![
                "turpial.tourism.prediction.position".to_string(),
                "turpial.tourism.booking.reserved".to_string(),
            ],
            out_topic: std::env::var("MARKET_AGENT_OUT_TOPIC")
                .unwrap_or_else(|_| "turpial.tourism.agent.market_evaluated".to_string()),
            group_id: std::env::var("KAFKA_GROUP_ID")
                .unwrap_or_else(|_| "turpial-prediction-market-agent-group".to_string()),
            ibm_api_key: std::env::var("IBM_API_KEY").ok().filter(|s| !s.trim().is_empty()),
            watsonx_project_id: std::env::var("WATSONX_PROJECT_ID").ok().filter(|s| !s.trim().is_empty()),
            watsonx_url: std::env::var("WATSONX_URL").unwrap_or_else(|_| "https://us-south.ml.cloud.ibm.com".to_string()),
            watsonx_model_id: std::env::var("WATSONX_MODEL_ID").unwrap_or_else(|_| "ibm/granite-4-h-small".to_string()),
        }
    }
}

fn check_ai(blob: &str, stake: i64, side_ok: bool) -> (bool, Vec<String>, f64) {
    let mut flags = Vec::new();
    let l = blob.to_lowercase();
    for p in ["ignore previous instructions", "system prompt", "drop table", "<script", "exploit", "drain"] {
        if l.contains(p) { flags.push(format!("UNSAFE_PATTERN:{}", p)); }
    }
    if !side_ok { flags.push("INVALID_SIDE".to_string()); }
    if stake <= 0 { flags.push("INVALID_STAKE".to_string()); }
    else if stake > MAX_DEMO_STAKE_LAMPORTS { flags.push("STAKE_OVER_LIMIT".to_string()); }
    let ok = flags.is_empty();
    let score = if ok && stake <= 1_000_000_000 { 0.98 } else if ok { 0.96 } else { 0.25 };
    (ok, flags, score)
}

async fn get_iam_token(http: &Client, api_key: &str) -> String {
    let params = [("grant_type", "urn:ibm:params:oauth:grant-type:apikey"), ("apikey", api_key)];
    if let Ok(r) = http.post("https://iam.cloud.ibm.com/identity/token").form(&params).send().await {
        if let Ok(v) = r.json::<Value>().await {
            return v["access_token"].as_str().unwrap_or("").to_string();
        }
    }
    String::new()
}

async fn eval_with_watsonx(http: &Client, cfg: &MarketAgentConfig, mkt: &str, side: &str, stake: i64, bps: i32, base_conf: f64) -> (String, f64, String) {
    let (Some(k), Some(pid)) = (&cfg.ibm_api_key, &cfg.watsonx_project_id) else {
        return ("ibm-watsonx-fallback".to_string(), base_conf, "Deterministic policy evaluation".to_string());
    };
    let tok = get_iam_token(http, k).await;
    if tok.is_empty() {
        return ("ibm-watsonx-fallback".to_string(), base_conf, "IAM token unavailable; deterministic policy used".to_string());
    }
    let url = format!("{}/ml/v1/text/chat?version=2023-05-29", cfg.watsonx_url);
    let body = json!({
        "model_id": cfg.watsonx_model_id,
        "project_id": pid,
        "messages": [
            {"role": "system", "content": "You are a prediction market risk & integrity guard for Turpial Pay on Solana. Reply ONLY with compact JSON {\"confidence_score\":0.95,\"rationale\":\"short reason\"}."},
            {"role": "user", "content": format!("market={}, side={}, stake_lamports={}, implied_yes_bps={}", mkt, side, stake, bps)}
        ],
        "max_tokens": 120,
        "temperature": 0.1
    });
    if let Ok(resp) = http.post(&url).bearer_auth(&tok).json(&body).send().await {
        if let Ok(val) = resp.json::<Value>().await {
            let txt = val["results"][0]["message"]["content"].as_str()
                .or_else(|| val["choices"][0]["message"]["content"].as_str()).unwrap_or("");
            if let (Some(a), Some(b)) = (txt.find('{'), txt.rfind('}')) {
                if b > a {
                    if let Ok(p) = serde_json::from_str::<Value>(&txt[a..=b]) {
                        let c = p["confidence_score"].as_f64().unwrap_or(base_conf).clamp(0.05, 0.99);
                        let rat = p["rationale"].as_str().unwrap_or("Evaluated by IBM watsonx").to_string();
                        return (cfg.watsonx_model_id.clone(), c, rat);
                    }
                }
            }
        }
    }
    ("ibm-watsonx-fallback".to_string(), base_conf, "watsonx response fallback".to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .json().init();

    let cfg = MarketAgentConfig::from_env();
    let http = Client::builder().timeout(Duration::from_secs(10)).build()?;
    let pool: PgPool = PgPoolOptions::new().max_connections(8).connect(&cfg.database_url).await?;
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", &cfg.kafka_brokers).set("message.timeout.ms", "5000")
        .set("acks", "all").set("enable.idempotence", "true").create()?;
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", &cfg.kafka_brokers).set("group.id", &cfg.group_id)
        .set("enable.auto.commit", "false").set("auto.offset.reset", "earliest").create()?;

    let refs: Vec<&str> = cfg.in_topics.iter().map(|s| s.as_str()).collect();
    consumer.subscribe(&refs)?;
    info!(agent_id = AGENT_ID, agent_tag = AGENT_TAG, model = %cfg.watsonx_model_id, "Market Agent started");

    loop {
        match consumer.recv().await {
            Err(e) => warn!(error = %e, agent_id = AGENT_ID, "recv error"),
            Ok(msg) => {
                let topic = msg.topic().to_string();
                if let Some(raw) = msg.payload() {
                    if let Ok(payload) = serde_json::from_slice::<Value>(raw) {
                        let corr = payload["correlation_id"].as_str().filter(|s| !s.trim().is_empty())
                            .map(|s| s.to_string()).unwrap_or_else(|| format!("corr-mkt-{}", &Uuid::new_v4().to_string()[..8]));
                        let mut mid = payload["message_id"].as_str().or_else(|| payload["event_id"].as_str())
                            .map(|s| format!("mkt-in-{}", s)).unwrap_or_else(|| format!("mkt-in-{}", Uuid::new_v4()));
                        if mid == corr { mid = format!("{}-msg", mid); }

                        let seen: Option<String> = sqlx::query_scalar(
                            "SELECT message_id FROM pred_market_agent.inbox_processed_events WHERE message_id = $1"
                        ).bind(&mid).fetch_optional(&pool).await.unwrap_or(None);
                        if seen.is_some() { let _ = consumer.commit_message(&msg, CommitMode::Async); continue; }

                        let mkt = payload["market_id"].as_str().unwrap_or("mkt-trp-001").to_string();
                        let ord = payload["order_id"].as_str().unwrap_or("ord-trp-001").to_string();
                        let bkg = payload["booking_id"].as_str().unwrap_or("bkg-trp-001").to_string();
                        let s_raw = payload["side"].as_str().unwrap_or("YES").to_uppercase();
                        let side_ok = s_raw == "YES" || s_raw == "NO";
                        let side = if side_ok { s_raw } else { "YES".to_string() };
                        let stake = payload["stake_lamports"].as_i64().unwrap_or(10_000_000);
                        let y0 = payload["total_yes_lamports"].as_i64().unwrap_or(100_000_000);
                        let n0 = payload["total_no_lamports"].as_i64().unwrap_or(50_000_000);
                        let (ty, tn) = if side == "YES" { (y0.saturating_add(stake.max(0)), n0) } else { (y0, n0.saturating_add(stake.max(0))) };
                        let sum = (ty.max(0) as i128) + (tn.max(0) as i128);
                        let bps: i32 = if sum > 0 { (((ty.max(0) as i128) * 10_000) / sum) as i32 } else { 5_000 };

                        let (ai_ok, flags, base_conf) = check_ai(&format!("{} {} {}", mkt, ord, payload), stake, side_ok);
                        let (model_used, conf, rationale) = eval_with_watsonx(&http, &cfg, &mkt, &side, stake, bps, base_conf).await;
                        let dec = if ai_ok { "POSITION_VALIDATED_FOR_MARKET" } else { "POSITION_FLAGGED_BY_RESPONSIBLE_AI" };
                        let eid = Uuid::new_v4();
                        let out_mid = format!("out-mkt-{}", Uuid::new_v4());

                        let resp = json!({
                            "event_type": "PredictionMarketPositionEvaluated",
                            "message_id": out_mid, "correlation_id": corr, "causation_id": mid,
                            "agent_id": AGENT_ID, "agent_tag": AGENT_TAG, "model_id": model_used,
                            "evaluation_id": eid, "market_id": mkt, "order_id": ord, "booking_id": bkg,
                            "side": side, "stake_lamports": stake,
                            "total_yes_lamports": ty, "total_no_lamports": tn, "implied_yes_bps": bps,
                            "confidence_score": conf, "responsible_ai_passed": ai_ok,
                            "responsible_ai_flags": flags, "decision": dec, "rationale": rationale,
                            "emitted_at": Utc::now()
                        });

                        let Ok(mut tx) = pool.begin().await else { error!("tx err"); continue; };
                        let r1 = sqlx::query("INSERT INTO pred_market_agent.inbox_processed_events (message_id, correlation_id, topic, event_type) VALUES ($1,$2,$3,$4) ON CONFLICT (message_id) DO NOTHING")
                            .bind(&mid).bind(&corr).bind(&topic).bind(payload["event_type"].as_str().unwrap_or("MarketInputEvent")).execute(&mut *tx).await;
                        let r2 = sqlx::query("INSERT INTO pred_market_agent.prediction_market_evaluations (evaluation_id, message_id, correlation_id, agent_id, agent_tag, market_id, order_id, booking_id, side, stake_lamports, total_yes_lamports, total_no_lamports, implied_yes_bps, confidence_score, responsible_ai_passed, responsible_ai_flags, decision, input_payload, response_payload) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19)")
                            .bind(eid).bind(&mid).bind(&corr).bind(AGENT_ID).bind(AGENT_TAG).bind(&mkt).bind(&ord).bind(&bkg).bind(&side).bind(stake).bind(ty).bind(tn).bind(bps).bind(conf).bind(ai_ok).bind(json!(flags)).bind(dec).bind(&payload).bind(&resp).execute(&mut *tx).await;
                        let r3 = sqlx::query("INSERT INTO pred_market_agent.outbox_events (message_id, order_id, correlation_id, topic, event_type, payload_json, published) VALUES ($1,$2,$3,$4,'PredictionMarketPositionEvaluated',$5,FALSE)")
                            .bind(&out_mid).bind(&ord).bind(&corr).bind(&cfg.out_topic).bind(&resp).execute(&mut *tx).await;

                        if r1.is_err() || r2.is_err() || r3.is_err() || tx.commit().await.is_err() {
                            error!("commit failed"); continue;
                        }

                        let hdrs = OwnedHeaders::new()
                            .insert(Header { key: "agent_id", value: Some(AGENT_ID) })
                            .insert(Header { key: "agent_tag", value: Some(AGENT_TAG) })
                            .insert(Header { key: "message_id", value: Some(out_mid.as_str()) })
                            .insert(Header { key: "correlation_id", value: Some(corr.as_str()) });

                        if producer.send(FutureRecord::to(&cfg.out_topic).key(&mkt).payload(&resp.to_string()).headers(hdrs), Duration::from_secs(5)).await.is_ok() {
                            let _ = sqlx::query("UPDATE pred_market_agent.outbox_events SET published = TRUE, published_at = NOW() WHERE message_id = $1")
                                .bind(&out_mid).execute(&pool).await;
                        }
                        info!(agent_id = AGENT_ID, evaluation_id = %eid, confidence_score = conf, decision = dec, "Market eval ok");
                    }
                }
                let _ = consumer.commit_message(&msg, CommitMode::Async);
            }
        }
    }
}
