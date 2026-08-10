// =============================================
// IMPORTS / MODULES
// =============================================

// Import komponen dari Axum
use axum::{
    routing::get,          // Untuk membuat route GET
    response::Html,        // Untuk mengirim response HTML
    Router,                // Untuk menggabungkan semua route
    extract::State,        // Untuk mengakses state aplikasi
};

// Import untuk Templating
use tera::{Tera, Context};

// Import untuk state management
use std::sync::Arc;

// Import untuk file statis
use tower_http::services::ServeDir;

// Import untuk logging
use tracing::info;

// Import untuk waktu
use chrono::Local;



// =============================================
// STRUCT / STATE
// =============================================

// Struct untuk menyimpan state aplikasi
// Kita simpan instance Tera di sini agar bisa diakses dari semua handler
struct AppState {
    templates: Tera,
}


// =============================================
// HANDLERS (Fungsi yang menangani request)
// =============================================

/// Handler untuk halaman utama (index)
/// URL: /
async fn index_handler(State(state): State<Arc<AppState>>) -> Html<String> {
    info!("Menampilkan halaman utama");
    
    // Buat konteks untuk template
    let mut context = Context::new();
    context.insert("title", "DemX");
    
    // Render template index.html
    let rendered = state
        .templates
        .render("index.html", &context)
        .unwrap_or_else(|e| {
            eprintln!("Error rendering template: {}", e);
            "Error loading page".to_string()
        });
    
    Html(rendered)
}

/// Handler untuk endpoint /api/sapa
/// Mengembalikan sapaan dalam bentuk HTML
async fn sapa_handler() -> Html<String> {
    info!("Endpoint /api/sapa dipanggil");
    
    // Daftar sapaan random
    let sapaan = [
        "Halo! Selamat datang di DemX! 👋",
        "Senang bertemu denganmu! 😊",
        "Apa kabar? Semoga harimu menyenangkan! ✨",
        "DemX siap membantumu! 💪",
        "Terima kasih sudah mengunjungi DemX! 🌟",
    ];
    
    // Pilih sapaan random
    let index = rand::random::<usize>() % sapaan.len();
    let pesan = sapaan[index];
    
    // Kembalikan HTML
    Html(format!(
        "<div style='animation: fadeIn 0.5s;'>
            <p style='font-size: 1.5rem; color: #667eea;'>✨ {}</p>
            <p style='font-size: 0.9rem; color: #999; margin-top: 10px;'>
                (Sapaan dari server Rust 🦀)
            </p>
        </div>",
        pesan
    ))
}

/// Handler untuk endpoint /api/waktu
/// Mengembalikan waktu saat ini
async fn waktu_handler() -> Html<String> {
    info!("Endpoint /api/waktu dipanggil");
    
    // Dapatkan waktu sekarang
    let now = Local::now();
    let waktu = now.format("%H:%M:%S");
    let tanggal = now.format("%d %B %Y");
    
    // Kembalikan HTML
    Html(format!(
        "<div style='animation: fadeIn 0.5s;'>
            <p style='font-size: 1.5rem; color: #764ba2;'>🕐 {}</p>
            <p style='font-size: 1rem; color: #666;'>{}</p>
            <p style='font-size: 0.9rem; color: #999; margin-top: 10px;'>
                (Waktu dari server Rust 🦀)
            </p>
        </div>",
        waktu, tanggal
    ))
}


// =============================================
// MAIN FUNCTION
// =============================================

#[tokio::main]
async fn main() {
    // ===== SETUP LOGGING =====
    // Inisialisasi logger agar kita bisa melihat log di terminal
    tracing_subscriber::fmt()
        .with_env_filter("info")  // Hanya tampilkan log level info ke atas
        .init();
    
    info!("🚀 Memulai server DemX...");
    
    // ===== SETUP TEMPLATE ENGINE =====
    info!("📁 Memuat template dari folder 'templates/'...");
    
    // Load semua file .html dari folder templates
    let tera = match Tera::new("template/**/*.html") {
        Ok(t) => {
            info!("✅ Template berhasil dimuat");
            t
        }
        Err(e) => {
            eprintln!("❌ Error loading templates: {}", e);
            std::process::exit(1);
        }
    };
    
    // Buat state aplikasi
    let shared_state = Arc::new(AppState { templates: tera });
    
    // ===== SETUP ROUTER =====
    info!("🛣️ Mengatur route...");
    
    let app = Router::new()
        // Route untuk halaman utama
        .route("/", get(index_handler))
        
        // Route untuk API endpoints
        .route("/api/sapa", get(sapa_handler))
        .route("/api/waktu", get(waktu_handler))
        
        // Sajikan file statis dari folder 'static', 'img', dan 'video'
        .nest_service("/static", ServeDir::new("static"))
        .nest_service("/img", ServeDir::new("img"))
        .nest_service("/video", ServeDir::new("video"))
        
        // Bagikan state ke semua handler
        .with_state(shared_state);
    
    // ===== START SERVER =====
    let port = 3000;
    let addr = format!("127.0.0.1:{}", port);
    
    info!("🌐 Server berjalan di http://{}", addr);
    info!("📡 Tekan Ctrl+C untuk menghentikan server");
    info!("");
    info!("✨ DemX siap digunakan!");
    info!("");
    info!("📋 Endpoints yang tersedia:");
    info!("   GET /          - Halaman utama");
    info!("   GET /api/sapa  - Sapaan random");
    info!("   GET /api/waktu - Waktu saat ini");
    info!("   GET /static/*  - File statis (CSS)");
    info!("   GET /img/*     - File gambar");
    info!("   GET /video/*   - File video");
    
    // Bind ke alamat dan port
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap_or_else(|e| {
        eprintln!("❌ Gagal bind ke {}: {}", addr, e);
        std::process::exit(1);
    });
    
    // Jalankan server dengan graceful shutdown
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c()
                .await
                .expect("Gagal menginisialisasi handler Ctrl+C");
            info!("Menerima sinyal shutdown (Ctrl+C). Mematikan server secara aman...");
        })
        .await
    {
        eprintln!("❌ Server error: {}", e);
    }
}