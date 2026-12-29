-- Odak karnesi: turun duraklatılmadan çalışılan parçaları.

CREATE TABLE focus_runs (
    session_id bigint      NOT NULL REFERENCES focus_sessions ON DELETE CASCADE,
    started_at timestamptz NOT NULL,
    ended_at   timestamptz NOT NULL CHECK (ended_at >= started_at),
    -- Süren parça yazıldıkça aynı satır uzar.
    PRIMARY KEY (session_id, started_at)
);
