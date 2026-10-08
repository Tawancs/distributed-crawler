# Distributed Crawler

A highly scalable, concurrent, distributed web crawler written in Rust. It utilizes Redis as a central orchestrator to manage multiple crawling jobs, deduplicate URLs, and track statistics dynamically across multiple worker nodes.

## Architecture

This crawler is designed with scalability and high concurrency in mind:
- **Redis via Docker**: Redis serves as the core orchestration queue. It runs inside Docker with an attached volume for persistence and a healthcheck for stability.
- **Data Isolation**: 
  - There are two global/shared variables in Redis (`shared:frontier` for the queue and `shared:submitted_urls`).
  - Everything else is strictly scoped per job using the `crawler-task::<job-id>::...` namespace (like `visited`, `status`, and `stats`). This ensures distinct crawls never interfere with each other's deduplication sets or metrics.
- **Connection Model**: 
  - Each worker node spins up **two distinct Redis connections**. 
  - The first is a pure synchronous connection on a separate OS thread dedicated entirely to listening to the queue via `BLPOP`.
  - The second is an async `MultiplexedConnection` used by workers for writing and updating data.
- **Concurrency**: 
  - Outbound HTTP requests are capped at `10` concurrent tasks per worker node via a Tokio semaphore. 
  - By passing cloned multiplexer connections into the Tokio tasks instead of locking behind an `Arc<Mutex>`, worker threads can stream commands to Redis fully concurrently without blocking each other.

## Getting Started

### 1. Configure the Environment
Before starting, set up your local environment variables by copying the provided example file:
```bash
cp .env.example .env
```
Open the `.env` file and configure your Redis connection. **NOTE:** It is critical that the port number in the `REDIS_URL` precisely matches the `REDIS_PORT`!

Example `.env`:
```env
REDIS_PORT=6379
REDIS_URL=redis://127.0.0.1:6379
```

### 2. Start Redis
The crawler relies on Redis to orchestrate its queues. Start it in the background using Docker Compose:
```bash
docker-compose up -d
```

### 3. Install the CLI
Install the binary globally to use the `crawl` command from anywhere:
```bash
cargo install --path .
```

## Commands

The CLI exposes 5 core commands to control and monitor the distributed crawl:

### 1. Spin up a Worker Node
```bash
crawl node
```
Boots up a worker node instance. It will instantly connect to the `shared:frontier` Redis queue and patiently wait for work. You can spin up as many of these nodes as you want across multiple terminal windows or machines.

### 2. Submit a Job
```bash
crawl submit <URL>
```
Generates a unique Job ID, ties the crawl strictly to the base URL of the target domain, and injects the payload into the `shared:frontier` queue for your active nodes to pick up.

### 3. Check Job Status
```bash
crawl status <JOB_ID>
```
Takes a snapshot of a job's progress. Shows the total pages successfully crawled, pages currently waiting in the frontier, pages actively in-flight being processed by nodes, and whether the job is currently `RUNNING` or `DONE`.

### 4. Follow Job Status
```bash
crawl status -f <JOB_ID>
```
Live-streams the job status. Similar to `tail -f`, this will continuously poll Redis and clear the terminal to provide a beautiful, real-time updating dashboard of the crawl's progress until the frontier is completely exhausted.

### 5. View Job Analytics
```bash
crawl stats <JOB_ID>
```
Fetches the parsed metrics for the job natively from Redis. Prints a formatted summary of the total files crawled, the distinct file extensions found, the total word count extracted, and a specific tally of the extensions found on the site (e.g. `html`, `css`, `js`).

## Testing

A `testsite` folder is included in the repository containing a mini-website with interlinked pages and various file extensions (`.html`, `.css`, `.js`, `.svg`) to test the crawler's capabilities.

1. **Serve the test site locally:**
   Open a terminal and start a local HTTP server in the `testsite` directory.
   ```bash
   cd testsite
   python3 -m http.server 8080
   ```

2. **Start your crawler nodes:**
   In another terminal, start one or more worker nodes.
   ```bash
   crawl node
   ```

3. **Submit the job:**
   In a third terminal, submit the local test site URL.
   ```bash
   crawl submit http://localhost:8080/
   ```

4. **Monitor the progress:**
   Grab the `job-id` returned by the submit command and watch the live status.
   ```bash
   crawl status -f <job-id>
   ```

5. **View the results:**
   Once the status reads `DONE`, check out the analytics to see the extracted extensions and word counts!
   ```bash
   crawl stats <job-id>
   ```