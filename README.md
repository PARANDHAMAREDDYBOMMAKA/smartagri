# Smart Agri

Weather and alerts for a farm, on Android, iOS and the web.

```
app/          screens (Expo Router)
components/   shared interface pieces
lib/          API client, session, theme, weather helpers
edge/         Cloudflare Worker in front of the API
server/       Rust API (Axum), database migrations, tests
```

## Run it

1. Copy `.env.example` to `.env` and fill it in.
2. `npm install`
3. `npm run server` starts the API on port 8080 and creates the database tables.
4. In a second terminal, `npm start`. Scan the QR code with Expo Go, or press `w` for the web.

The phone and computer must be on the same Wi-Fi.

| Setting | Where it comes from |
|---|---|
| `DATABASE_URL` | Neon, Connect |
| `UPSTASH_REDIS_*` | Upstash, Redis, REST API. Login limits and caching |
| `QSTASH_*` | Upstash, QStash. Only used once the server has a public address |
| `BREVO_API_KEY` | Brevo, SMTP & API, API Keys |
| `EMAIL_FROM` | A sender verified in Brevo. If empty, emails are printed in the server terminal |

## Test it

```
npm run typecheck
cd server && cargo test && cargo build
DATABASE_URL=postgres://localhost/throwaway python3 smoke_test.py --live
```

The smoke test needs an empty throwaway database, never the real one.

## Deploy it

Cloudflare serves the website and passes `/api` to the Rust server on Render. Everyone, including
the phone app, uses the Cloudflare address.

1. Make a long random secret with `openssl rand -hex 32`. Both sides need it as `EDGE_SECRET`.
2. Cloudflare: run `npx wrangler login`, `npm run build:web`, then `npm run deploy:web`. Note the
   `workers.dev` address it prints.
3. Run `npx wrangler secret put EDGE_SECRET --config edge/wrangler.jsonc` and paste the secret.
4. Push to GitHub. In Render, choose New, Blueprint, and pick the repository.
5. Fill in the settings above, plus `EDGE_SECRET`, and `WEB_ORIGIN` set to the `workers.dev` address.
6. If Render gives you a different address from the one in `edge/wrangler.jsonc`, change it there.
7. For automatic website updates, add `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` to the
   GitHub repository's secrets.

GitHub Actions tests only what changed, then publishes the website. Render deploys the server after
the tests pass. On start, the server sets up an hourly QStash timer that checks every farm.

For a phone build, set `EXPO_PUBLIC_API_URL` to the `workers.dev` address.

## Limits to know about

- Open-Meteo's free service and CallMeBot are for personal, non-commercial use.
- The 5-day farm plan follows simple rules in `server/weather/work.rs`. It does not know the crop or soil.
- CallMeBot sees the phone number and the text of each alert. Its key is stored in the database.
- Place suggestions come from Photon's public server, which slows down heavy use.
- A pincode gives weather for the centre of its area, which all its villages share.

Weather data by [Open-Meteo.com](https://open-meteo.com). Places © OpenStreetMap contributors.
