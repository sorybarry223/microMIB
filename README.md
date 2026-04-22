# microMIB

Lightweight **SNMP walk / MIB tree** app: a **TypeScript (Vite)** web UI and a **Rust (Axum)** local HTTP service that runs **Net-SNMP** CLI tools (`snmptranslate`, `snmpwalk`).

- **Option 3 architecture**: the browser (or any HTTP client) talks to the Rust API; Rust does not parse ASN.1—it shells out to the same commands you would run by hand.
- **Docker** image: UI + API + `snmp` in one container.

## Requirements (native dev on Ubuntu)

```bash
sudo apt install curl snmp snmp-mibs-downloader
# Rust, Node, Docker as you prefer
```

## API (Rust)

- `GET /api/health` – `{ "ok": true, "service": "micromib" }`
- `POST /api/mib/tree` – body: `{ "mib_dir", "mib_name" }` – runs `snmptranslate -Tp` in `spawn_blocking`, returns JSON tree
- `POST /api/snmp/walk` – body: `{ "ip", "community", "mib_dir", "mib_name", "oid" }` – runs `snmpwalk` in `spawn_blocking`

`STATIC_DIR` (optional) points to the Vite `dist/` folder; when set, the same process serves the SPA and falls back to `index.html` for client routes.

## Develop locally

**Terminal 1 – backend** (from `backend/`):

```bash
cd backend
RUST_LOG=info cargo run --release
# listens on 0.0.0.0:8080 by default; API-only if STATIC_DIR unset
```

**Terminal 2 – frontend** (Vite proxies `/api` to `http://127.0.0.1:8080`):

```bash
cd frontend
npm install
npm run dev
```

Open the URL Vite prints (e.g. `http://127.0.0.1:5173`).

**Serve UI from Rust (single port)** – build the frontend, then run the server with `STATIC_DIR`:

```bash
cd frontend && npm install && npm run build
cd ../backend
STATIC_DIR=../frontend/dist cargo run --release
# open http://127.0.0.1:8080
```

## Run with Docker (release)

From the repository root (where the `Dockerfile` lives):

```bash
docker compose up --build
# Open http://localhost:8080 — same process serves the Vite build and `/api/*`.
```

The image installs the Debian `snmp` package (not Ubuntu’s `snmp-mibs-downloader`). For custom MIBs, mount a host directory and set **MIB dir** in the UI, for example in `docker-compose.yml`:

```yaml
volumes:
  - $HOME/.snmp/mibs:/mibs:ro
```

Then use `/mibs` as the MIB directory in the app.

## Tests (Rust)

```bash
cd backend
cargo test
```

Unit tests cover the MIB tree parser; integration tests hit `GET /api/health` and a bad `POST /api/mib/tree` (no `snmp` needed).

## Layout

```text
microMIB/
├── backend/          # Rust (Axum, Tokio, tests)
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── app.rs
│   │   ├── snmp.rs
│   │   └── tree.rs
│   └── tests/
├── frontend/         # Vite + TypeScript
├── Dockerfile
├── docker-compose.yml
└── README.md
```

## License

Use as you like for personal or internal work.
