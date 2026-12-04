FROM node:26-trixie-slim AS node

FROM rust:1.100-trixie

WORKDIR /app
COPY --from=node /usr/local/ /usr/local/

ENV CARGO_BUILD_BUILD_DIR=/app/target/build-cache \
    APP_ENV=local \
    APP_DEBUG=true \
    APP_URL=http://localhost:8000 \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    VITE_DEV_HOST=0.0.0.0 \
    VITE_DEV_ORIGIN=http://localhost:5173 \
    DB_CONNECTION=postgres \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=database

COPY package.json package-lock.json ./
RUN npm ci

COPY . .

EXPOSE 8000 5173
CMD ["sh", "-ec", "export APP_KEY=\"${APP_KEY:-base64:$(node -p 'require(\"node:crypto\").randomBytes(32).toString(\"base64\")')}\"; cargo run --locked -- migrate; exec npm run dev"]
