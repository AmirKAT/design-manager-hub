FROM rust:1.100-bookworm AS build

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY api ./api
RUN cargo build --release --locked -p dmh-api

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=build /src/target/release/dmh-api /usr/local/bin/dmh-api
USER 65534:65534
CMD ["dmh-api"]
