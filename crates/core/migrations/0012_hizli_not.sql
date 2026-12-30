-- Hızlı not: notun alındığı program, editördeyse proje klasörü.

-- tracked_apps'e bağlı değildir: Aktivite kaydı silinince not değişmesin, not
-- alınan program da Aktivite'de belirmesin.
ALTER TABLE ideas
    -- macOS'un program kimliği, örneğin com.apple.Safari.
    ADD COLUMN bundle_id text CHECK (bundle_id <> ''),
    ADD COLUMN app_name  text CHECK (app_name <> ''),
    ADD COLUMN folder    text CHECK (folder <> ''),
    ADD CONSTRAINT ideas_source_check CHECK (
        (bundle_id IS NULL) = (app_name IS NULL)
        AND (folder IS NULL OR bundle_id IS NOT NULL)
    );
