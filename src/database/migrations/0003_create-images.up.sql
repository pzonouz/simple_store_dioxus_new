CREATE TABLE files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name varchar UNIQUE NOT NULL,
    url TEXT NOT NULL
);
CREATE TABLE files_products(
    id uuid PRIMARY KEY default gen_random_uuid(),
    file_id uuid references files(id) on delete cascade,
    product_id uuid references products(id) on delete cascade
);
CREATE TABLE files_categories(
    id uuid PRIMARY KEY default gen_random_uuid(),
    file_id uuid references files(id) on delete cascade,
    category_id uuid references categories(id) on delete cascade
)