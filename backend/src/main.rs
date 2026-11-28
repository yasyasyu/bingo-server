use backend::{build_app, find_dist_dir, state::AppState};
use std::fs::File;
use std::io::{self, BufRead};
use std::net::{IpAddr, UdpSocket};
use std::path::Path;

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

    // フロントエンド (dist) も同じサーバーから配信する
    let dist = find_dist_dir();
    match &dist {
        Some(d) => println!("serving frontend from {}", d.display()),
        None => println!("dist not found: API only mode (use `npm run dev` for frontend)"),
    }
    let app = build_app(state, dist.as_deref());

    let port = 3000;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    println!("  この PC から:       http://localhost:{port}/");
    if let Some(ip) = lan_ip() {
        println!("  同じ LAN の端末から: http://{ip}:{port}/");
    }
    axum::serve(listener, app).await.unwrap();
}

/// LAN 内から見たこの PC の IP アドレスを調べる
///
/// UDP ソケットを外向きに connect すると、OS が使う送信元アドレスが分かる
/// (UDP の connect はパケットを送らないので、ネットワークにつながっていなくても安全)。
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}
