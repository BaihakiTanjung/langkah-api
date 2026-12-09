-- Auth schema: users, provider identities, sessions (spec.md §4.4).
--
-- Three tables because the two login methods must share one account: a Google
-- user who later sets a password is still one `users` row with two `identities`
-- rows, not two accounts that cannot see each other's orders.

CREATE SCHEMA IF NOT EXISTS auth;

-- Case-insensitive email comparison belongs in the type, not in every query:
-- `WHERE email = 'Bai@x.com'` must find `bai@x.com` without a lower() wrapper
-- that would defeat the unique index.
CREATE EXTENSION IF NOT EXISTS citext;

CREATE TABLE auth.users (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email         citext NOT NULL UNIQUE,
    -- NULL means "this account has no password" (Google-only). A separate
    -- boolean would let the two fields disagree.
    password_hash text,
    display_name  text,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE auth.identities (
    id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id          uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    provider         text NOT NULL CHECK (provider IN ('password', 'google')),
    -- Google's `sub` claim, or the user id itself for the password provider.
    -- The unique pair is what makes "log in again" an upsert instead of a
    -- duplicate account.
    provider_subject text NOT NULL,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT identities_provider_subject_unique UNIQUE (provider, provider_subject)
);

CREATE INDEX identities_user_idx ON auth.identities (user_id);

CREATE TABLE auth.sessions (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    -- sha256 of the cookie value. The raw token exists only in the browser, so
    -- a database dump cannot be replayed as a login.
    token_hash bytea NOT NULL UNIQUE,
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    user_agent text,
    ip         text
);

CREATE INDEX sessions_user_idx ON auth.sessions (user_id);
-- The sweeper (and any future DELETE ... WHERE expires_at < now()) needs this;
-- without it every insert-time cleanup is a seq scan.
CREATE INDEX sessions_expires_idx ON auth.sessions (expires_at);
