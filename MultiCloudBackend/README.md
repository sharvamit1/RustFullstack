# Multi Cloud Backend
A portable, platform-aware Rust backend built with Axum. This application is engineered to automatically detect its environment at startup and configure its runtime routing architecture accordingly, completely preventing cloud vendor lock-in.

---

## 💻 Local Development (Native Rust)

For fast local development, run the server natively without any container overhead.

### 1. Run the Server
Open terminal in the project root directory and execute:
```cmd
cargo run
```
* **Detected Environment:** `LocalStandalone`
* **Local Listening Port:** `9001`

### 2. Core API Testing Endpoints
* **Fetch All Products:**  
  `http://127.0.0.1:9001/products`
* **Fetch Product by ID:**  
  `http://127.0.0.1:9001/products/3`
* **Filter by Title Only:**  
  `http://127.0.0.1:9001/products/query?title=product`
* **Filter by Price Boundaries Only:**  
  `http://127.0.0.1:9001/products/query?min_price=50.0&max_price=200.0`
* **Advanced Multi-Filter Sorting Execution:**  
  `http://127.0.0.1:9001/products/query?title=product&min_price=10.0&max_price=500.0&sort=asc`

---

## 🚀 Native Cloud Deployment (Render)

Optimized for **Render's Native Rust Runtime**, deploy directly from source control without managing container orchestrations.

### How it works:
1. Connect GitHub repository to a new **Render Web Service**.
2. Select **Rust** as the environment runtime.
3. Render automatically injects a `PORT` environment variable during the server boot sequence.
4. The core `CloudRuntime::detect()` engine automatically switches to `GlobalContainer` mode and safely binds Axum to `0.0.0.0:${PORT}`.

---

## 🐳 Backup Container Options (Multi Cloud Portability)

Optional, deploy to any containerized platform (such as GCP, AWS, Azure, OCI, or similar)

### 1. Configuration Profiles (`Cargo.toml`)
The release configuration is heavily optimized for ultra-small container sizes:
* Aggressive size reduction via `opt-level = "z"`.
* Global dead-code stripping using Link-Time Optimization (`lto = true`).
* Unused symbol trimming with `strip = true`.

### 2. Multi Stage Docker (Build)
To compile and package the application using preserved multi-stage pipeline, run:
```cmd
docker build -t multicloudbackend:latest .
```
* **Stage 1 (Builder):** Uses a secure isolated Linux engine to compile dependencies and optimize binary structures.
* **Stage 2 (Runner):** Extracts only the finalized binary into a bare-bones production image, ensuring a minimal storage footprint.