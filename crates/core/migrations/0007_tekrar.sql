-- Tekrar eden iş: bitince sıradaki günün işi yeni bir satır olarak gelir.

ALTER TABLE tasks
    -- Haftanın günleri: pazartesi 1, salı 2, çarşamba 4, pazar 64.
    ADD COLUMN repeat_days         smallint CHECK (repeat_days BETWEEN 1 AND 127),
    ADD COLUMN repeat_month_day    smallint CHECK (repeat_month_day BETWEEN 1 AND 31),
    -- İşin ait olduğu tekrar. Erken başlayınca planned_for bugüne çekilir, bu kalır.
    ADD COLUMN repeat_day          date,
    -- Hangi işin devamı. Bir işin tek devamı olur.
    ADD COLUMN repeat_of           bigint UNIQUE REFERENCES tasks ON DELETE SET NULL,
    -- Ek süre katılmamış tahmin.
    ADD COLUMN first_estimate_secs integer CHECK (first_estimate_secs > 0),
    ADD CONSTRAINT tasks_repeat_is_whole
        CHECK (num_nonnulls(repeat_days, repeat_month_day) = num_nonnulls(repeat_day)),
    ADD CONSTRAINT tasks_subtask_has_no_repeat
        CHECK (parent_id IS NULL OR repeat_day IS NULL);

-- Eski işlerin ilk tahmini bilinmez, şimdiki süreleri yazılır.
UPDATE tasks SET first_estimate_secs = estimate_secs;
