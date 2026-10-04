# distributed-crawler

## Running the Application

1. Copy the environment template:
   ```bash
   cp .env.example .env
   ```
   *(Update the `.env` file if necessary)*

2. Start the Redis service using Docker:
   ```bash
   docker-compose up -d
   ```

3. Run the crawler application:
   ```bash
   cargo run
   ```

4. To shut down the Redis service:
   ```bash
   docker-compose down
   ```