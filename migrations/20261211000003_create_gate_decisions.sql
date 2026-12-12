CREATE TABLE gate_decisions (
    id               UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id          UUID        NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    gate             TEXT        NOT NULL CHECK (gate IN ('gate_1','gate_2')),
    decision         TEXT        NOT NULL CHECK (decision IN ('approved','rejected','feedback')),
    karan_note       TEXT,
    rejection_reason TEXT,
    decided_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX gate_decisions_item_gate
    ON gate_decisions (item_id, gate);

CREATE TRIGGER gate_decisions_updated_at
    BEFORE UPDATE ON gate_decisions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
