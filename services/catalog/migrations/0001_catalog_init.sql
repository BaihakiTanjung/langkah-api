-- Catalog schema bootstrap. M4 owns the real tables (spec.md §2); this file
-- exists so `sqlx migrate run` has something to run and the CI matrix proves
-- the migration pipeline works before tables land.
--
-- Deliberately only: the schema + pg_trgm, which the spec requires for product
-- search (spec.md §2.6). Adding tables here would collide with M4's DDL.

CREATE SCHEMA IF NOT EXISTS catalog;

CREATE EXTENSION IF NOT EXISTS pg_trgm;
