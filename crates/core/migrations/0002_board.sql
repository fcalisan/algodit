-- Board: proje, sütun, kategori, alt iş ve özel alanlar.

CREATE TABLE projects (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name       text NOT NULL CHECK (name <> ''),
    -- Kanban ve liste aynı işlerin iki görünümüdür.
    view       text NOT NULL DEFAULT 'board' CHECK (view IN ('board', 'list')),
    -- En son açılan proje, program açılınca geri gelir.
    opened_at  timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now()
);

-- "Bitti" burada durmaz: biten iş completed_at ile bilinir ve geri alınınca
-- eski sütununa döner.
CREATE TABLE board_columns (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id bigint NOT NULL REFERENCES projects ON DELETE CASCADE,
    name       text NOT NULL CHECK (name <> ''),
    position   double precision NOT NULL,
    UNIQUE (project_id, id)
);

CREATE TABLE categories (
    id    bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name  text NOT NULL UNIQUE CHECK (name <> ''),
    -- Temadaki etiket renginin sırası.
    color smallint NOT NULL CHECK (color >= 0)
);

ALTER TABLE tasks
    ADD COLUMN project_id  bigint REFERENCES projects ON DELETE CASCADE,
    ADD COLUMN column_id   bigint,
    ADD COLUMN category_id bigint REFERENCES categories ON DELETE SET NULL,
    ADD COLUMN parent_id   bigint REFERENCES tasks ON DELETE CASCADE,
    ADD CONSTRAINT tasks_column_in_project
        FOREIGN KEY (project_id, column_id) REFERENCES board_columns (project_id, id),
    ADD CONSTRAINT tasks_project_has_column
        CHECK ((project_id IS NULL) = (column_id IS NULL)),
    ADD CONSTRAINT tasks_subtask_has_no_project
        CHECK (parent_id IS NULL OR project_id IS NULL),
    -- Projesi de günü de olmayan iş hiçbir ekranda görünmez.
    ADD CONSTRAINT tasks_visible
        CHECK (project_id IS NOT NULL OR parent_id IS NOT NULL OR planned_for IS NOT NULL);

CREATE INDEX tasks_project ON tasks (project_id);
CREATE INDEX tasks_parent ON tasks (parent_id);

CREATE TABLE fields (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id bigint NOT NULL REFERENCES projects ON DELETE CASCADE,
    name       text NOT NULL CHECK (name <> ''),
    kind       text NOT NULL
        CHECK (kind IN ('text', 'number', 'date', 'flag', 'select', 'multi', 'range')),
    min_value  double precision,
    max_value  double precision,
    position   double precision NOT NULL,
    CHECK (num_nonnulls(min_value, max_value) = CASE kind WHEN 'range' THEN 2 ELSE 0 END),
    CHECK (min_value < max_value)
);

CREATE INDEX fields_project ON fields (project_id);

CREATE TABLE field_options (
    id       bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    field_id bigint NOT NULL REFERENCES fields ON DELETE CASCADE,
    name     text NOT NULL CHECK (name <> ''),
    position double precision NOT NULL,
    UNIQUE (field_id, id)
);

-- Metin, sayı, tarih, onay ve aralık değerleri.
CREATE TABLE field_values (
    task_id      bigint NOT NULL REFERENCES tasks ON DELETE CASCADE,
    field_id     bigint NOT NULL REFERENCES fields ON DELETE CASCADE,
    text_value   text,
    number_value double precision,
    date_value   date,
    flag_value   boolean,
    PRIMARY KEY (task_id, field_id),
    CHECK (num_nonnulls(text_value, number_value, date_value, flag_value) = 1)
);

-- Tek ve çoklu seçim değerleri.
CREATE TABLE field_value_options (
    task_id   bigint NOT NULL REFERENCES tasks ON DELETE CASCADE,
    field_id  bigint NOT NULL,
    option_id bigint NOT NULL,
    PRIMARY KEY (task_id, option_id),
    FOREIGN KEY (field_id, option_id) REFERENCES field_options (field_id, id) ON DELETE CASCADE
);
