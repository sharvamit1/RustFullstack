use serde_json::json;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::env;
use std::future::Future;
use std::pin::Pin;
use std::fmt;
use tokio::net::TcpListener;
 
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use axum::http::Method;
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

// ==========================================
// 1. Core Domain Types & Errors
// ==========================================

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub id: u32,
    pub title: String,
    pub price: f64,
}

#[derive(Debug, PartialEq)]
pub enum RepositoryError {
    NotFound(String),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepositoryError::NotFound(msg) => write!(f, "Not Found: {}", msg),
        }
    }
}

impl std::error::Error for RepositoryError {}

impl IntoResponse for RepositoryError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            RepositoryError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
        };

        let body = Json(json!({
            "success": false,
            "error": {
                "message": error_message,
                "code": status.as_u16()
            }
        }));

        (status, body).into_response()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SortOrder {
    Ascending,
    Descending,
}

// ==========================================
// 2. Query Configuration & Builder
// ==========================================

#[derive(Debug)]
pub struct ProductQuery {
    pub title: Option<String>,
    pub min_price: f64,
    pub max_price: f64,
    pub sort: Option<SortOrder>,
}

impl Default for ProductQuery {
    fn default() -> Self {
        Self {
            title: None,
            min_price: 0.0,
            max_price: f64::MAX,
            sort: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct ProductQueryBuilder {
    query: ProductQuery,
}

impl ProductQueryBuilder {
    pub fn title_contains(mut self, title: Option<String>) -> Self {
        self.query.title = title;
        self
    }

    pub fn with_min_price(mut self, min: f64) -> Self {
        self.query.min_price = min;
        self
    }

    pub fn with_max_price(mut self, max: f64) -> Self {
        self.query.max_price = max;
        self
    }

    pub fn sort_by_price(mut self, order: Option<SortOrder>) -> Self {
        self.query.sort = order;
        self
    }

    pub fn build(self) -> ProductQuery {
        self.query
    }
}

// ==========================================
// 3. Repository & Dynamic Wrapper
// ==========================================

pub type RepositoryResult<'a, T> = Pin<Box<dyn Future<Output = Result<T, RepositoryError>> + Send + 'a>>;

pub trait ProductRepository: Send + Sync + 'static {
    fn find_all(&self) -> RepositoryResult<'_, Vec<Product>>;
    fn find_by_id(&self, id: u32) -> RepositoryResult<'_, Product>;
    fn combined_query(&self, query: ProductQuery) -> RepositoryResult<'_, Vec<Product>>;
    fn save(&self, product: Product) -> RepositoryResult<'_, Product>;
    fn delete(&self, id: u32) -> RepositoryResult<'_, ()>;
}

#[derive(Clone)]
pub struct DynProductRepository(Arc<dyn ProductRepository>);

impl DynProductRepository {
    pub fn new<R: ProductRepository>(repo: R) -> Self {
        Self(Arc::new(repo))
    }
}

impl ProductRepository for DynProductRepository {
    fn find_all(&self) -> RepositoryResult<'_, Vec<Product>> {
        self.0.find_all()
    }

    fn find_by_id(&self, id: u32) -> RepositoryResult<'_, Product> {
        self.0.find_by_id(id)
    }

    fn combined_query(&self, query: ProductQuery) -> RepositoryResult<'_, Vec<Product>> {
        self.0.combined_query(query)
    }

    fn save(&self, product: Product) -> RepositoryResult<'_, Product> {
        self.0.save(product)
    }

    fn delete(&self, id: u32) -> RepositoryResult<'_, ()> {
        self.0.delete(id)
    }
}

// ==========================================
// 4. Memory Persistence Implementation
// ==========================================

pub struct InMemoryProductRepository {
    pub products: Mutex<Vec<Product>>,
    pub file_path: String,
}

impl ProductRepository for InMemoryProductRepository {
    fn find_all(&self) -> RepositoryResult<'_, Vec<Product>> {
        Box::pin(async move {
            let products = self.products.lock().await;
            Ok(products.clone())
        })
    }

    fn find_by_id(&self, id: u32) -> RepositoryResult<'_, Product> {
        Box::pin(async move {
            let products = self.products.lock().await;
            products
                .iter()
                .find(|p| p.id == id)
                .cloned()
                .ok_or_else(|| RepositoryError::NotFound(format!("Product with ID {} not found", id)))
        })
    }

    fn combined_query(&self, query: ProductQuery) -> RepositoryResult<'_, Vec<Product>> {
        Box::pin(async move {
            let products = self.products.lock().await;
            let mut results: Vec<Product> = products
                .iter()
                .filter(|p| {
                    if let Some(ref term) = query.title {
                        if !p.title.to_lowercase().contains(&term.to_lowercase()) {
                            return false;
                        }
                    }
                    p.price >= query.min_price && p.price <= query.max_price
                })
                .cloned()
                .collect();

            if let Some(sort_order) = query.sort {
                results.sort_by(|a, b| match sort_order {
                    SortOrder::Ascending => a.price.total_cmp(&b.price),
                    SortOrder::Descending => b.price.total_cmp(&a.price),
                });
            }

            Ok(results)
        })
    }

    fn save(&self, mut product: Product) -> RepositoryResult<'_, Product> {
        Box::pin(async move {
            let mut products = self.products.lock().await;

            if let Some(index) = products.iter().position(|p| p.id == product.id) {
                products[index] = product.clone();
            } else {
                let next_id = products.iter().map(|p| p.id).max().unwrap_or(0) + 1;
                product.id = next_id;
                products.push(product.clone());
            }

            let serialized = serde_json::to_string_pretty(&*products)
                .map_err(|e| RepositoryError::NotFound(format!("Serialization failure: {}", e)))?;

            tokio::fs::write(&self.file_path, serialized)
                .await
                .map_err(|e| RepositoryError::NotFound(format!("Disk write failure: {}", e)))?;

            Ok(product)
        })
    }
	
    fn delete(&self, id: u32) -> RepositoryResult<'_, ()> {
        Box::pin(async move {
            let mut products = self.products.lock().await;
            
            let index = products
                .iter()
                .position(|p| p.id == id)
                .ok_or_else(|| RepositoryError::NotFound(format!("Product with ID {} not found", id)))?;
                
            products.remove(index);

            let serialized = serde_json::to_string_pretty(&*products)
                .map_err(|e| RepositoryError::NotFound(format!("Serialization failure: {}", e)))?;

            tokio::fs::write(&self.file_path, serialized)
                .await
                .map_err(|e| RepositoryError::NotFound(format!("Disk write failure: {}", e)))?;

            Ok(())
        })
    }
}

// ==========================================
// 5. Web Layer View Models & Extractors
// ==========================================

#[derive(Serialize)]
pub struct ProductResponse {
    pub id: u32,
    pub title: String,
    pub price: f64,
}

impl From<Product> for ProductResponse {
    fn from(p: Product) -> Self {
        Self { id: p.id, title: p.title, price: p.price }
    }
}

#[derive(Deserialize)]
pub struct QueryParams {
    pub title: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
    pub sort: Option<String>, 
}

// ==========================================
// 6. API Route Handlers
// ==========================================

async fn get_all_products(
    State(repo): State<DynProductRepository>,
) -> Result<Json<Vec<ProductResponse>>, RepositoryError> {
    let products = repo.find_all().await?;
    let response = products.into_iter().map(ProductResponse::from).collect();
    Ok(Json(response))
}

async fn get_product_by_id(
    Path(id): Path<u32>,
    State(repo): State<DynProductRepository>,
) -> Result<Json<ProductResponse>, RepositoryError> {
    let product = repo.find_by_id(id).await?;
    Ok(Json(ProductResponse::from(product)))
}

async fn get_products_by_query(
    Query(params): Query<QueryParams>,
    State(repo): State<DynProductRepository>,
) -> Result<Json<Vec<ProductResponse>>, RepositoryError> {
    let sort_by_price = match params.sort.as_deref() {
        Some("asc") => Some(SortOrder::Ascending),
        Some("desc") => Some(SortOrder::Descending),
        _ => None,
    };

    let query_params = ProductQueryBuilder::default()
        .title_contains(params.title) 
        .with_min_price(params.min_price.unwrap_or(0.0))
        .with_max_price(params.max_price.unwrap_or(f64::MAX))
        .sort_by_price(sort_by_price)
        .build();

    let matches = repo.combined_query(query_params).await?;
    let response = matches.into_iter().map(ProductResponse::from).collect();
    Ok(Json(response))
}

async fn save_product(
    State(repo): State<DynProductRepository>,
    Json(payload): Json<Product>,
) -> Result<Json<Product>, RepositoryError> {
    let saved_product = repo.save(payload).await?;
    Ok(Json(saved_product))
}

async fn delete_product_by_id(
    Path(id): Path<u32>,
    State(repo): State<DynProductRepository>,
) -> Result<StatusCode, RepositoryError> {
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ==========================================
// 7. Multi-Cloud Environment Routing Engine
// ==========================================

#[derive(Debug)]
pub enum CloudRuntime {
    AwsLambda,
    AzureFunctions { port: u16 },
    GlobalContainer { port: u16 },
    OracleOci { target: String },
    GenericPaaS { port: u16 },
    LocalStandalone { port: u16 },
}

impl CloudRuntime {
    pub fn detect() -> Self {
        if env::var("AWS_LAMBDA_RUNTIME_API").is_ok() {
            return Self::AwsLambda;
        }
        if let Ok(port_str) = env::var("FUNCTIONS_CUSTOMHANDLER_PORT") {
            if let Ok(port) = port_str.parse::<u16>() { return Self::AzureFunctions { port }; }
        }
        if let Ok(port_str) = env::var("PORT") {
            if let Ok(port) = port_str.parse::<u16>() { return Self::GlobalContainer { port }; }
        }
        if let Ok(target) = env::var("FN_LISTENER") {
            return Self::OracleOci { target };
        }
        if let Ok(port_str) = env::var("APP_PORT") {
            if let Ok(port) = port_str.parse::<u16>() { return Self::GenericPaaS { port }; }
        }
        
        Self::LocalStandalone { port: 9001 }
    }

    pub fn parse_oci_address(target: &str) -> String {
        let clean = target.replace("http://", "").replace("tcp://", "");
        if clean.contains(':') { clean } else { format!("127.0.0.1:{}", clean) }
    }
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("RamRamJi --- Initializing Multi-Cloud Production Back-end ---");

    let json_file_path = "products.json";
    
    if tokio::fs::metadata(json_file_path).await.is_err() {
        tokio::fs::write(json_file_path, "[]").await?;
    }

    let file_content = std::fs::read_to_string(json_file_path)
        .map_err(|e| format!("Critical: Could not read file '{}'. Error: {}", json_file_path, e))?;

    let initial_products: Vec<Product> = serde_json::from_str(&file_content)
        .map_err(|e| format!("Critical: Failed to validate JSON schema structures. Error: {}", e))?;

    println!("Successfully hydrated repository index with {} records.", initial_products.len());

    // Concrete initialization
    let raw_repo = InMemoryProductRepository {
        products: Mutex::new(initial_products),
        file_path: json_file_path.to_string(),
    };

    // Erase type explicitly right here! Wrap it inside the modern opaque boundary struct.
    let repo = DynProductRepository::new(raw_repo);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers(Any);

    let app = Router::new()
        .route("/products", get(get_all_products))
        .route("/products/{id}", get(get_product_by_id).delete(delete_product_by_id))
        .route("/products/query", get(get_products_by_query))
        .route("/products/save", post(save_product))
        .layer(cors)
        .with_state(repo);

    match CloudRuntime::detect() {
        CloudRuntime::AwsLambda => {
            println!("Lambda environment detected. Serving via AWS API Gateway proxy abstraction.");
            lambda_http::run(app).await?;
        }
        CloudRuntime::AzureFunctions { port } => {
            let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
            println!("Azure Functions active. Listening internally on target port: {}", port);
            axum::serve(listener, app).await?;
        }
        CloudRuntime::GlobalContainer { port } => {
            let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
            println!("Global Container Engine active. Listening on public port: {}", port);
            axum::serve(listener, app).await?;
        }
        CloudRuntime::OracleOci { target } => {
            println!("Oracle OCI Functions instance found. Parsing binding target: {}", target);
            let addr = CloudRuntime::parse_oci_address(&target);
            let listener = TcpListener::bind(&addr).await?;
            axum::serve(listener, app).await?;
        }
        CloudRuntime::GenericPaaS { port } => {
            let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
            println!("Generic PaaS Container execution layer active. Binding to port: {}", port);
            axum::serve(listener, app).await?;
        }
        CloudRuntime::LocalStandalone { port } => {
            let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
            println!("Standalone local mode active. Development server available at: http://127.0.0.1:{}", port);
            axum::serve(listener, app).await?;
        }
    }

    Ok(())
}