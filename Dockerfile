FROM rust:1-slim AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p magouilles

FROM debian:stable-slim
COPY --from=build /app/target/release/magouilles /magouilles
ENV PORT=8080
EXPOSE 8080
CMD ["/magouilles"]
