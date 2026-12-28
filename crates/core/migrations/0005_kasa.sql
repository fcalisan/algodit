-- Kasanın anahtarı iki kez kilitli durur: ana parolayla ve kurtarma koduyla.
CREATE TABLE vault_keys (
    kind       text    PRIMARY KEY CHECK (kind IN ('password', 'recovery')),
    salt       bytea   NOT NULL CHECK (octet_length(salt) = 16),
    memory_kib integer NOT NULL CHECK (memory_kib > 0),
    passes     integer NOT NULL CHECK (passes > 0),
    sealed_key bytea   NOT NULL CHECK (octet_length(sealed_key) = 72)
);

-- Başlığı ve türü dahil bütün kayıt `sealed` içindedir. Numarayı program verir,
-- çünkü şifre o numaraya bağlıdır.
CREATE TABLE vault_items (
    id     bigint PRIMARY KEY CHECK (id > 0),
    sealed bytea  NOT NULL CHECK (octet_length(sealed) > 40)
);
