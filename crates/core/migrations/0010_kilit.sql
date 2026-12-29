-- Program kilidi: odak sürerken kapalı duran programlar ve alınan izinler.

ALTER TABLE tracked_apps ADD COLUMN locked boolean NOT NULL DEFAULT false;

CREATE TABLE unlocks (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    app_id       bigint NOT NULL REFERENCES tracked_apps ON DELETE CASCADE,
    -- İş silinse de sebep kalır.
    task_id      bigint REFERENCES tasks ON DELETE SET NULL,
    reason       text NOT NULL CHECK (reason <> ''),
    -- Boşsa izin iş bitene kadardır.
    planned_secs integer CHECK (planned_secs > 0),
    created_at   timestamptz NOT NULL DEFAULT now()
);
