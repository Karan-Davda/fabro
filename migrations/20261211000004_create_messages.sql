CREATE TABLE messages (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id      UUID        REFERENCES items(id) ON DELETE SET NULL,
    from_agent   TEXT        NOT NULL,
    to_agent     TEXT        NOT NULL,
    message_type TEXT        NOT NULL
                 CHECK (message_type IN
                   ('request','result','question','objection','handoff')),
    body         TEXT        NOT NULL,
    parent_id    UUID        REFERENCES messages(id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TRIGGER messages_updated_at
    BEFORE UPDATE ON messages
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
