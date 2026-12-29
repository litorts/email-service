FROM rust:1.101-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home emailsvc
WORKDIR /app
COPY --from=build /src/target/release/castbar-email-service /usr/local/bin/castbar-email-service
USER emailsvc
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --retries=3 \
    CMD curl -fsS 127.0.0.1:8000/health || exit 1
CMD ["castbar-email-service"]
