-- Fikir bulutu: fikirler ve bağlı oldukları projeler ile işler.

CREATE TABLE ideas (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title      text NOT NULL CHECK (title <> ''),
    body_md    text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Fikrin bağlı olduğu proje ya da iş.
CREATE TABLE idea_links (
    idea_id    bigint NOT NULL REFERENCES ideas ON DELETE CASCADE,
    project_id bigint REFERENCES projects ON DELETE CASCADE,
    task_id    bigint REFERENCES tasks ON DELETE CASCADE,
    CHECK (num_nonnulls(project_id, task_id) = 1),
    UNIQUE NULLS NOT DISTINCT (idea_id, project_id, task_id)
);

CREATE INDEX idea_links_project ON idea_links (project_id);
CREATE INDEX idea_links_task ON idea_links (task_id);
