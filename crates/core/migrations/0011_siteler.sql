-- Site kilidi: odak sürerken tarayıcıda açılmayan siteler.

CREATE TABLE sites (
    id     bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name   text NOT NULL UNIQUE CHECK (name <> ''),
    -- Listeden çıkan sitenin satırı ve sebepleri durur.
    locked boolean NOT NULL DEFAULT true
);

-- İzin ya bir programın ya da bir sitenindir.
ALTER TABLE unlocks
    ALTER COLUMN app_id DROP NOT NULL,
    ADD COLUMN site_id bigint REFERENCES sites ON DELETE CASCADE,
    ADD CONSTRAINT unlocks_target_check CHECK (num_nonnulls(app_id, site_id) = 1);
