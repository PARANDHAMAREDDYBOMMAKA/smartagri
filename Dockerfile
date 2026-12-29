FROM rust:1-bookworm AS build
WORKDIR /server
COPY server/Cargo.toml server/Cargo.lock ./
RUN echo 'fn main() {}' > main.rs && cargo build --release --locked
COPY server .
RUN touch main.rs && cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /server/target/release/smart-agri-server .
ENV APP_ENV=production
USER nobody
CMD ["./smart-agri-server"]
