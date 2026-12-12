CREATE TABLE tools (
    id               UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name             TEXT        NOT NULL UNIQUE,
    repo_url         TEXT,
    commit_hash      TEXT,
    license          TEXT,
    status           TEXT        NOT NULL DEFAULT 'candidate'
                     CHECK (status IN
                       ('candidate','quarantine','staging','trial',
                        'promoted','rejected','retired')),
    pipeline_stage   TEXT,
    call_method      TEXT        NOT NULL
                     CHECK (call_method IN ('http','cli','subprocess')),
    sandbox_config   JSONB,
    trial_started_at TIMESTAMPTZ,
    promoted_at      TIMESTAMPTZ,
    notes            TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TRIGGER tools_updated_at
    BEFORE UPDATE ON tools
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
