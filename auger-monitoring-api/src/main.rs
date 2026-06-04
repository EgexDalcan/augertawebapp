use axum::{
    routing::get,
    Router,
};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use tower_http::cors::CorsLayer;
use tokio::net::TcpListener;
use auger_monitoring_api::{diagdata::{diag_data_handler, download_diag_csv}, realtimedata::realtime_handler, plotdata::plot_handler, stationlist::list_stations};

#[tokio::main]
async fn main() {
    let manager = SqliteConnectionManager::file("/etc/xbfisher/station_database.db");

    let pool = Pool::new(manager).expect("Failed to create DB pool");

    let app = Router::new()
        .route("/api/stations/realtime", get(realtime_handler))
        .route("/api/stations/{station_no}/diag", get(diag_data_handler))
        .route("/api/stations/{station_no}/diag/download", get(download_diag_csv))
        .route("/api/stations/{station_no}/plot", get(plot_handler))
        .route("/api/stations", get(list_stations))
        .layer(CorsLayer::permissive())
        .with_state(pool);

    println!("Monitoring API running on http://localhost:4000");
    
    let listener = TcpListener::bind("0.0.0.0:4000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

