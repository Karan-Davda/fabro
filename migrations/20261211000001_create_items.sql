CREATE TABLE items (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title         TEXT        NOT NULL,
    source_type   TEXT        NOT NULL
                  CHECK (source_type IN
                    ('hackathon','tool_test','build','work_concept','inbox_link')),
    content_type  TEXT        NOT NULL
                  CHECK (content_type IN
                    ('post','reel','carousel','document_post','thread')),
    platforms     TEXT[]      NOT NULL DEFAULT '{}',
    current_stage TEXT        NOT NULL DEFAULT 'ingest'
                  CHECK (current_stage IN
                    ('ingest','scout','plan','gate_1','research',
                     'demo','draft','produce','qc','gate_2','publish','measure')),
    karan_take    TEXT,
    raw_url       TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE FUNCTION set_updated_at() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$;

CREATE TRIGGER items_updated_at
    BEFORE UPDATE ON items
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
