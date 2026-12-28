-- Günün görevleri: her gün üç küçük görev, biten bonus puan kazandırır.

CREATE TABLE challenges (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    day          date     NOT NULL DEFAULT current_date,
    kind         text     NOT NULL CHECK (kind IN ('finish', 'morning', 'minutes', 'round', 'overdue')),
    target       integer  NOT NULL CHECK (target > 0),
    -- Gün başında yazılır; hedef sonradan değişse de aynı kalır.
    bonus        integer  NOT NULL CHECK (bonus > 0),
    completed_at timestamptz,
    UNIQUE (day, kind)
);
