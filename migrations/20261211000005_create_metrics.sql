CREATE TABLE metrics (
    id             UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id        UUID        NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    platform       TEXT        NOT NULL
                   CHECK (platform IN ('linkedin','x','instagram')),
    captured_at    TIMESTAMPTZ NOT NULL,
    views          BIGINT      NOT NULL DEFAULT 0,
    likes          BIGINT      NOT NULL DEFAULT 0,
    comments       BIGINT      NOT NULL DEFAULT 0,
    shares         BIGINT      NOT NULL DEFAULT 0,
    follows_gained INT         NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (item_id, platform, captured_at)
);

CREATE TRIGGER metrics_updated_at
    BEFORE UPDATE ON metrics
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
