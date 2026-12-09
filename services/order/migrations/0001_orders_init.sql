-- Orders schema bootstrap. M6 owns the real tables (spec.md §3); this file
-- exists so `sqlx migrate run` has something to run before those land.

CREATE SCHEMA IF NOT EXISTS orders;
