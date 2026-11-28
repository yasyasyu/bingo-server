use backend::{build_app, config::Config, find_dist_dir, state::AppState};
use std::net::{IpAddr, UdpSocket};

const HELP: &str = "\
使い方: backend.exe [オプション]

オプション:
  -q, --quiet   起動時の表示を、読み込んだシードと警告・エラーだけにする
                (config.toml の quiet = true と同じ)
  -h, --help    この説明を表示する";

/// 起動時のメッセージの出し方
struct Output {
    /// true なら、シードと警告・エラー以外は出さない
    quiet: bool,
}

impl Output {
    /// 通常のメッセージ (quiet のときは出さない)
    fn info(&self, message: impl AsRef<str>) {
        if !self.quiet {
            println!("{}", message.as_ref());
        }
    }

    /// 設定などを読んだときのメッセージ。「警告」で始まるものは quiet でも出す
    fn note(&self, note: &str) {
        if note.starts_with("警告") {
            eprintln!("  {note}");
        } else {
            self.info(format!("  {note}"));
        }
    }
}

#[tokio::main]
async fn main() {
    // コマンドラインのオプション
    let mut quiet_flag = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-q" | "--quiet" => quiet_flag = true,
            "-h" | "--help" => {
                println!("{HELP}");
                return;
            }
            other => eprintln!(
                "警告: 知らないオプションなので無視します: {other} (--help で使い方を表示)"
            ),
        }
    }

    // 設定の読み込みと範囲チェック
    // 間違っていたら、理由を表示して終了します (当日に気づけるように)。
    let loaded = Config::load().unwrap_or_else(|e| exit_with_error(&e));
    loaded
        .config
        .validate()
        .unwrap_or_else(|e| exit_with_error(&e));
    let config = &loaded.config;
    let out = Output {
        quiet: quiet_flag || config.quiet,
    };

    match &loaded.source {
        Some(path) => out.info(format!("config: {}", path.display())),
        None => out.info("config: (デフォルト値)"),
    }
    for note in &loaded.notes {
        out.note(note);
    }
    out.info(format!(
        "  port = {}, bingo.max_number = {}, amida.prize_count = {}",
        config.port, config.bingo.max_number, config.amida.prize_count
    ));
    out.info(format!(
        "  effects.bingo_spin_ms = {}, effects.amida_step_ms = {}",
        config.effects.bingo_spin_ms, config.effects.amida_step_ms
    ));

    // シードの計算
    // seeds.txt の各行の数 (0 以上の整数) を SHA-256 にかけて、256 ビットのシードを作ります。
    // これにより、外部からシード値を制御し、再現性を確保します。
    let seed = config.resolve_seed(&loaded.base_dir);
    for note in &seed.notes {
        out.note(note);
    }
    // 読み込んだシードは quiet でも必ず出す
    println!("Seed: {}", seed.seed.display_text());
    out.info(format!("  (内部のハッシュ: {})", seed.seed.to_hex()));

    // 初期状態の作成
    // アプリケーション全体で共有される状態（ビンゴ、あみだくじ）を初期化します。
    // 前回の状態が data/ に保存されていれば、続きから再開します。
    let data_dir = loaded.base_dir.join("data");
    out.info(format!("data: {}", data_dir.display()));
    let (state, notes) = AppState::restore(config, seed.seed, data_dir);
    for note in &notes {
        out.note(note);
    }

    // フロントエンド (dist) も同じサーバーから配信する
    let dist = find_dist_dir();
    match &dist {
        Some(d) => out.info(format!("serving frontend from {}", d.display())),
        None => eprintln!("警告: dist が見つからないため、API だけを配信します (画面は `npm run dev` で開いてください)"),
    }
    let app = build_app(state, dist.as_deref());

    let port = config.port;
    let listener = match tokio::net::TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => l,
        Err(e) => exit_with_error(&format!(
            "ポート {port} で待ち受けできません ({e})。\
             すでに backend.exe が起動していないか確認してください"
        )),
    };
    out.info(format!("listening on {}", listener.local_addr().unwrap()));
    out.info(format!("  この PC から:       http://localhost:{port}/"));
    if let Some(ip) = lan_ip() {
        out.info(format!("  同じ LAN の端末から: http://{ip}:{port}/"));
        out.info(format!("  スマホで名前を入力: http://{ip}:{port}/entry"));
    }
    axum::serve(listener, app).await.unwrap();
}

/// エラーを表示して終了する
///
/// Windows でダブルクリック起動した場合、すぐに終了するとウィンドウが閉じて
/// メッセージが読めないので、Enter キーが押されるまで待ちます。
fn exit_with_error(message: &str) -> ! {
    eprintln!("エラー: {message}");
    eprintln!();
    eprintln!("Enter キーで終了します...");
    let _ = std::io::stdin().read_line(&mut String::new());
    std::process::exit(1);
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
