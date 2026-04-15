use axum::extract::ConnectInfo;
use axum::{Json, Router, extract::State, routing::post};
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::generation::LogitsProcessor;
use candle_transformers::models::llama::{Cache, Llama, LlamaConfig};
use hf_hub::{Repo, api::sync::ApiBuilder};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokenizers::Tokenizer;
use tokio::sync::Mutex;
use tower_http::services::ServeDir;
use tracing::info;
use tracing_subscriber;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Deserialize)]
struct AnalysisRequest {
    dockerfile_content: String,
}

#[derive(Serialize)]
struct AnalysisResponse {
    analysis: String,
}

struct AppState {
    model: Llama,
    tokenizer: Tokenizer,
    device: Device,
    config: candle_transformers::models::llama::Config,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!("{}=debug,tower_http=debug", env!("CARGO_CRATE_NAME")).into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Detect NVIDIA GPU on DigitalOcean
    let device = Device::Cpu;

    // Using TinyLlama-1.1B for fast, token-free inference
    let api = ApiBuilder::new().build()?;
    let repo = api.repo(Repo::model(
        "TinyLlama/TinyLlama-1.1B-Chat-v1.0".to_string(),
    ));

    info!("Loading model weights into CPU VRAM...");
    let tokenizer_path = repo.get("tokenizer.json")?;
    let config_path = repo.get("config.json")?;
    let weights_path = repo.get("model.safetensors")?;

    let tokenizer = Tokenizer::from_file(tokenizer_path).map_err(anyhow::Error::msg)?;
    let llama_config: LlamaConfig = serde_json::from_reader(std::fs::File::open(config_path)?)?;
    let config = llama_config.into_config(false);

    let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[weights_path], DType::F32, &device)? };
    let model = Llama::load(vb, &config)?;

    let state = Arc::new(Mutex::new(AppState {
        model,
        tokenizer,
        device,
        config,
    }));

    let app = Router::new()
        .route("/api/v1/analyze", post(analyze_handler))
        .fallback_service(ServeDir::new("./build"))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state);

    info!("🚀 AI Microservice LIVE at http://0.0.0.0:8080");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}

async fn analyze_handler(
    State(state): State<Arc<Mutex<AppState>>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(payload): Json<AnalysisRequest>,
) -> Json<AnalysisResponse> {
    let s = state.lock().await;

    let prompt = format!(
        "<|system|>\nYou are a DevOps expert. Analyze this Dockerfile and suggest improvements.\n<|user|>\n{}\n<|assistant|>\n",
        payload.dockerfile_content
    );

    let tokens = s.tokenizer.encode(prompt, true).unwrap();
    let prompt_len = tokens.get_ids().len();
    let mut tokens_ids = tokens.get_ids().to_vec();
    let mut logits_processor = LogitsProcessor::new(42, Some(0.7), None);
    let mut cache = Cache::new(true, DType::F32, &s.config, &s.device).unwrap();

    for i in 0..400 {
        let context_size = if i > 0 { 1 } else { tokens_ids.len() };
        let start_pos = tokens_ids.len().saturating_sub(context_size);
        let input = Tensor::new(&tokens_ids[start_pos..], &s.device)
            .unwrap()
            .unsqueeze(0)
            .unwrap();

        let logits = s.model.forward(&input, start_pos, &mut cache).unwrap();
        let logits = logits.get(0).unwrap();
        let next_token = logits_processor.sample(&logits).unwrap();

        tokens_ids.push(next_token);

        if next_token == 2 {
            break;
        }
        info!(addr=%addr, current=%i,"{}",i);
    }

    let generated_text = s.tokenizer.decode(&tokens_ids[prompt_len..], true).unwrap();

    Json(AnalysisResponse {
        analysis: generated_text,
    })
}
