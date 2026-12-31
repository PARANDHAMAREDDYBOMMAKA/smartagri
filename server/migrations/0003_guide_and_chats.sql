ALTER TABLE farms
    ADD COLUMN crop_guide jsonb,
    ADD COLUMN sown_on date,
    ADD CONSTRAINT farms_guide_has_date CHECK ((crop_guide IS NULL) = (sown_on IS NULL));

CREATE TABLE chats (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title      text NOT NULL,
    open       boolean NOT NULL DEFAULT true,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX chats_user_idx ON chats(user_id, updated_at DESC);

INSERT INTO chats (user_id, title, created_at, updated_at)
SELECT user_id, left((array_agg(content ORDER BY id))[1], 80), min(created_at), max(created_at)
FROM chat_messages GROUP BY user_id;

ALTER TABLE chat_messages ADD COLUMN chat_id uuid REFERENCES chats(id) ON DELETE CASCADE;
UPDATE chat_messages m SET chat_id = c.id FROM chats c WHERE c.user_id = m.user_id;
ALTER TABLE chat_messages ALTER COLUMN chat_id SET NOT NULL;
DROP INDEX chat_messages_user_idx;
ALTER TABLE chat_messages DROP COLUMN user_id;
CREATE INDEX chat_messages_chat_idx ON chat_messages(chat_id, id);

CREATE TABLE sources (
    id      bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name    text NOT NULL,
    topic   text NOT NULL,
    url     text NOT NULL UNIQUE CHECK (url LIKE 'https://%'),
    enabled boolean NOT NULL DEFAULT true
);

INSERT INTO sources (name, topic, url) VALUES
    ('Napanta', 'prices', 'https://www.napanta.com/agri-commodity-prices/'),
    ('The Hindu BusinessLine', 'news', 'https://www.thehindubusinessline.com/economy/agri-business/feeder/default.rss'),
    ('Rural Voice', 'news', 'https://eng.ruralvoice.in/rss/latest-posts'),
    ('The Hindu', 'news', 'https://www.thehindu.com/news/national/andhra-pradesh/feeder/default.rss'),
    ('Tamil Nadu Agricultural University', 'crops', 'https://agritech.tnau.ac.in/agriculture/agri_index.html'),
    ('PM-Kisan', 'schemes', 'https://pmkisan.gov.in/'),
    ('Farm almanac, Telugu Wikipedia', 'almanac', 'https://te.wikipedia.org/wiki/వ్యవసాయ_పంచాంగం');

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE villages (
    id        bigint PRIMARY KEY,
    name      text NOT NULL,
    telugu    text,
    kind      text NOT NULL,
    mandal    text,
    district  text,
    state     text NOT NULL,
    latitude  double precision NOT NULL,
    longitude double precision NOT NULL
);
CREATE INDEX villages_name_idx ON villages USING gin (name gin_trgm_ops);
CREATE INDEX villages_telugu_idx ON villages USING gin (telugu gin_trgm_ops);
CREATE INDEX villages_position_idx ON villages (latitude, longitude);
