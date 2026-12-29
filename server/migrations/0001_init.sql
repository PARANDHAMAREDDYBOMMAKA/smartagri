CREATE TABLE users (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name          text NOT NULL,
    email         text NOT NULL UNIQUE CHECK (email = lower(email)),
    password_hash text NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE sessions (
    token_hash text PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL
);
CREATE INDEX sessions_user_idx ON sessions(user_id);

CREATE TABLE auth_codes (
    id            uuid PRIMARY KEY,
    kind          text NOT NULL CHECK (kind IN ('signup', 'reset')),
    email         text NOT NULL,
    name          text,
    password_hash text,
    code_hash     text NOT NULL,
    attempts      int NOT NULL DEFAULT 0,
    expires_at    timestamptz NOT NULL
);
CREATE INDEX auth_codes_expiry_idx ON auth_codes(expires_at);

CREATE TABLE farms (
    user_id      uuid PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    place        text NOT NULL,
    latitude     double precision NOT NULL CHECK (latitude BETWEEN -90 AND 90),
    longitude    double precision NOT NULL CHECK (longitude BETWEEN -180 AND 180),
    soil_type    text CHECK (soil_type IN ('black', 'red', 'alluvial', 'sandy')),
    water_source text CHECK (water_source IN ('rain', 'borewell', 'canal', 'tank')),
    updated_at   timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE channels (
    user_id          uuid PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    email_enabled    boolean NOT NULL DEFAULT true,
    daily_summary    boolean NOT NULL DEFAULT true,
    whatsapp_phone   text,
    whatsapp_key     text,
    CHECK ((whatsapp_phone IS NULL) = (whatsapp_key IS NULL))
);

CREATE TABLE alerts (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind       text NOT NULL,
    for_date   date NOT NULL,
    severity   text NOT NULL CHECK (severity IN ('info', 'watch', 'severe')),
    title      text NOT NULL,
    body       text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, kind, for_date)
);
CREATE INDEX alerts_feed_idx ON alerts(user_id, created_at DESC);

CREATE TABLE deliveries (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    alert_id   uuid NOT NULL REFERENCES alerts(id) ON DELETE CASCADE,
    channel    text NOT NULL CHECK (channel IN ('email', 'whatsapp')),
    status     text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'sending', 'sent', 'failed')),
    attempts   int NOT NULL DEFAULT 0,
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (alert_id, channel)
);
CREATE INDEX deliveries_open_idx ON deliveries(updated_at) WHERE status IN ('pending', 'sending');
