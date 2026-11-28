use axum::http::Method;
use backend::{build_router, state::AppState};
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use tower_http::cors::{Any, CorsLayer};


const SEEDS_FILE_PATH:&str = "seeds.txt";

/// シードファイルを読み込んでシード値を計算する
///
/// `seeds.txt` ファイルから数値を読み込み、それらを掛け合わせてシード値を生成します。
/// ファイルが存在しない場合やエラーが発生した場合は 0 を返します。
///
/// # Arguments
/// * `path` - シードファイルのパス
///
/// # Returns
/// * `u32` - 計算されたシード値
fn calculate_seed_from_file(path: &str) -> u32 {
    let path = Path::new(path);
    if !path.exists() {
        println!("Warning: seeds.txt not found. Using default seed.");
        return 0;
    }

    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error opening seeds.txt: {}", e);
            return 0;
        }
    };

    let mut seed: u32 = 1;
    for line in io::BufReader::new(file).lines() {
        if let Ok(line) = line {
            if let Ok(num) = line.trim().parse::<u32>() {
                // オーバーフローしてもラップアラウンドするように wrapping_mul を使用
                seed = seed.wrapping_mul(num);
            }
        }
    }

    println!("Calculated seed: {}", seed);
    seed
}

#[tokio::main]
async fn main() {
    // シードの計算
    // seeds.txt から数値を読み込み、それらを掛け合わせてシード値を生成します。
    // これにより、外部からシード値を制御し、再現性を確保します。
    let seed = calculate_seed_from_file(SEEDS_FILE_PATH);

    // 初期状態の作成
    // アプリケーション全体で共有される状態（ビンゴ、あみだくじ）を初期化します。
    let state = AppState::new(seed);

    // CORS設定
    // 開発環境向けに、全てのオリジンからのリクエストを許可しています。
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT])
        .allow_headers(Any);

    let app = build_router(state).layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
