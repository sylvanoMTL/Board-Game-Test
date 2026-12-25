FROM rust:1-slim AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p coalition

FROM debian:stable-slim
COPY --from=build /app/target/release/coalition /coalition
ENV PORT=8080
EXPOSE 8080
CMD ["/coalition"]
