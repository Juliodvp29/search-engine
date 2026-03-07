FROM rust:alpine AS rust-builder

WORKDIR /rust

RUN apk add --no-cache musl-dev

COPY services/search-core/Cargo.toml ./
COPY services/search-core/src/ ./src/

RUN cargo build --release

FROM node:22-alpine

WORKDIR /app

COPY services/api/package*.json ./
RUN npm install

COPY services/api/tsconfig.json ./
COPY services/api/src/ ./src/

RUN npm run build

COPY --from=rust-builder /rust/target/release/search-core /usr/local/bin/search-core

EXPOSE 3000

CMD ["node", "dist/index.js"]