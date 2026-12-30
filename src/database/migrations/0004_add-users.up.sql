CREATE TABLE users(
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT UNIQUE NOT NULL,
    first_name TEXT,
    last_name TEXT,
    address TEXT,
    phone TEXT UNIQUE,
    is_admin BOOLEAN NOT NULL DEFAULT False,
    is_active BOOLEAN NOT NULL DEFAULT False,
    password TEXT NOT NULL,
    token TEXT,
    token_expiration_date TIMESTAMPTZ
)