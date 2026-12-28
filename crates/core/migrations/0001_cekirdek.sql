-- Çekirdek döngü: iş, ritim, odak oturumu, mola, ayar.

CREATE TABLE rhythms (
    id        bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name      text    NOT NULL UNIQUE CHECK (name <> ''),
    work_secs integer NOT NULL CHECK (work_secs > 0),
    rest_secs integer NOT NULL CHECK (rest_secs > 0)
);

INSERT INTO rhythms (name, work_secs, rest_secs)
VALUES ('25-5', 1500, 300), ('45-15', 2700, 900);

CREATE TABLE tasks (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title         text NOT NULL CHECK (title <> ''),
    body_md       text NOT NULL DEFAULT '',
    -- Toplam süre; ek süre buna eklenir. Boşsa iş süresizdir.
    estimate_secs integer CHECK (estimate_secs > 0),
    -- Boşsa iş kesintisizdir.
    rhythm_id     bigint REFERENCES rhythms ON DELETE SET NULL,
    planned_for   date,
    position      double precision NOT NULL,
    completed_at  timestamptz,
    created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX tasks_open_by_day ON tasks (planned_for) WHERE completed_at IS NULL;

-- Her odak turu bir oturumdur.
CREATE TABLE focus_sessions (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- İş silinse de kazanılan puan kalır.
    task_id      bigint REFERENCES tasks ON DELETE SET NULL,
    planned_secs integer NOT NULL CHECK (planned_secs > 0),
    elapsed_secs integer NOT NULL DEFAULT 0 CHECK (elapsed_secs BETWEEN 0 AND planned_secs),
    state        text    NOT NULL DEFAULT 'running' CHECK (state IN ('running', 'paused', 'finished')),
    points       integer NOT NULL DEFAULT 0 CHECK (points >= 0),
    started_at   timestamptz NOT NULL DEFAULT now(),
    ended_at     timestamptz,
    CHECK ((state = 'finished') = (ended_at IS NOT NULL))
);

CREATE INDEX focus_sessions_task ON focus_sessions (task_id);
CREATE INDEX focus_sessions_started ON focus_sessions (started_at);
-- Aynı anda en çok bir açık oturum olabilir.
CREATE UNIQUE INDEX focus_sessions_one_open ON focus_sessions ((true)) WHERE state <> 'finished';

CREATE TABLE breaks (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id   bigint  NOT NULL UNIQUE REFERENCES focus_sessions ON DELETE CASCADE,
    planned_secs integer NOT NULL CHECK (planned_secs >= 0),
    ends_at      timestamptz NOT NULL,
    -- Mola sürerken boştur.
    taken_secs   integer CHECK (taken_secs >= 0),
    skipped      boolean NOT NULL DEFAULT false
);

CREATE TABLE settings (
    key   text PRIMARY KEY,
    value jsonb NOT NULL
);
