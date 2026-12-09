# rust-hello-memes

A dependency-free Rust web server that says hello and shows four original SVG memes.
It is the source for a Pantheon Sandbox Builder lab.

- `cargo run`, then open <http://localhost:8888/>. `PORT` changes the port.
- `GET /api` answers the lab health check.
- Requests are routed by their last path segment, so the app works under any proxy path prefix.
- `python3 tools/make_memes.py static/memes` regenerates the images.
- `Dockerfile.pantheon` is the text sent to Sandbox Builder. It expects the repository under `works/`.
