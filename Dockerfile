# Standalone FidesLayer identity verification service.
# The Auth0 tenant is the identity provider; this service owns verification and trusted principal projection.
FROM rust:1-bookworm AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY migrations migrations
COPY email-templates email-templates
COPY src src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates wget \
    && useradd --system --no-create-home --uid 10001 authservice \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/fideslayer-auth-service /usr/local/bin/fideslayer-auth-service

ENV AUTH0_ISSUER=https://fideslayer.us.auth0.com/ \
    AUTH0_JWKS_URL=https://fideslayer.us.auth0.com/.well-known/jwks.json \
    AUTH0_JWT_ALGORITHM=RS256

EXPOSE 8788
USER 10001:10001
ENTRYPOINT ["/usr/local/bin/fideslayer-auth-service"]
