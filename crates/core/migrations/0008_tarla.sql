-- Tarla: her günün hedefi. Hedef sonradan değişse de geçmiş günün başağı aynı kalır.

CREATE TABLE days (
    day  date    PRIMARY KEY,
    goal integer NOT NULL CHECK (goal > 0)
);

-- Eski günlerin hedefi saklanmamıştı, şimdiki hedef yazılır.
INSERT INTO days (day, goal)
SELECT day, greatest(1, coalesce(
           (SELECT value::integer FROM settings WHERE key = 'daily_goal'), 100))
FROM (SELECT started_at::date AS day FROM focus_sessions
      UNION
      SELECT day FROM challenges) known;
