CREATE TABLE categories (
    id UUID PRIMARY KEY NOT NULL DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    parent UUID REFERENCES categories(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS TRIGGER AS $$ BEGIN NEW.upated_at = now();
RETURN NEW;
END;
$$LANGUAGE plpgsql;
CREATE TRIGGER trg_categories_updated_at BEFORE
UPDATE ON categories FOR EACH ROW EXECUTE FUNCTION set_updated_at();