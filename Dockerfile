FROM node:26.14.0-trixie-slim@sha256:0266f6c9d930c7e62881a56f737231ea23fc02b0e96703da0784a09032f71389 AS node

FROM rust:1.100.1-trixie@sha256:6dcfb310c01d394058c01a3ab1ce8aea6a6c2b837ec4a8d0ce388251d7abcfc5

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
