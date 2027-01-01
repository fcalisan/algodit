-- Şemalar: kutular, oklar ve serbest çizgiler.

-- Notta yalnızca adresi durur: sema:<id>. Nottan silinen şema burada kalır: geri
-- alma ya da başka bir not onu kullanıyor olabilir.
CREATE TABLE drawings (
    -- Şemanın eklendiği an, mikrosaniye. Adres, satır yazılmadan nota girer.
    id         bigint PRIMARY KEY,
    body       jsonb NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now()
);
