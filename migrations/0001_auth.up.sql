-- Add up migration script here
CREATE TABLE
    users (
        id UUID PRIMARY KEY DEFAULT gen_random_uuid (),
        username TEXT NOT NULL UNIQUE,
        password_hash TEXT NOT NULL,
        role TEXT NOT NULL DEFAULT 'viewer',
        is_active BOOLEAN NOT NULL DEFAULT true,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now (),
        last_login TIMESTAMPTZ
    );

CREATE TABLE
    sessions (
        id UUID PRIMARY KEY DEFAULT gen_random_uuid (),
        user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
        refresh_token TEXT NOT NULL UNIQUE,
        expires_at TIMESTAMPTZ NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now (),
        ip_address TEXT
    );

CREATE EXTENSION IF NOT EXISTS timescaledb;

CREATE TABLE
    audit_log (
        id BIGSERIAL,
        ts TIMESTAMPTZ NOT NULL DEFAULT now (),
        user_id UUID REFERENCES users (id),
        username TEXT,
        action TEXT NOT NULL,
        resource TEXT,
        ip_address TEXT,
        success BOOLEAN NOT NULL,
        details JSONB
    );

SELECT
    create_hypertable ('audit_log', 'ts');