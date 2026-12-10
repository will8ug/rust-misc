# axum_test

A very basic axum API service.

## Try it

```bash
cargo run
# then:
curl http://127.0.0.1:3000/ping          # -> pong
curl -X POST "http://127.0.0.1:3000/sum?n=100"   # -> 5050
curl -X POST "http://127.0.0.1:3000/sum?n=-3"     # -> 400
```

The same calls are also available as an `.http` test script in [`test/requests.http`](test/requests.http) (VS Code REST Client / JetBrains HTTP Client).

## Tests

```bash
cargo test
```
