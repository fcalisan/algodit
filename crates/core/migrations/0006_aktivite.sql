-- Aktivite takibi: seçilen programlar ve kesintisiz çalışılan aralıklar.

CREATE TABLE tracked_apps (
    id        bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- macOS'un program kimliği, örneğin com.apple.Safari.
    bundle_id text    NOT NULL UNIQUE CHECK (bundle_id <> ''),
    name      text    NOT NULL CHECK (name <> ''),
    -- Takibi kapatmak eski süreleri silmez.
    enabled   boolean NOT NULL DEFAULT true
);

-- Aynı programda ve aynı ayrıntıda geçen kesintisiz süre. Gece yarısını aşmaz.
CREATE TABLE activity_spans (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    app_id     bigint NOT NULL REFERENCES tracked_apps ON DELETE CASCADE,
    started_at timestamptz NOT NULL,
    ended_at   timestamptz NOT NULL,
    -- Editörde proje klasörü ve dil, tarayıcıda site. Okunamadıysa boştur.
    project    text CHECK (project <> ''),
    language   text CHECK (language <> ''),
    site       text CHECK (site <> ''),
    CHECK (ended_at >= started_at),
    -- Süren aralık yazıldıkça aynı satır uzar.
    UNIQUE (app_id, started_at)
);

CREATE INDEX activity_spans_started ON activity_spans (started_at);
