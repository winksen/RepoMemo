#!/bin/sh
# Run once by the postgres image, when its volume is empty (V0.12.112): RepoMemo's own role and database. The server refuses
# to work as a superuser, and the superuser is left without a password, so it is reached from inside this container only:
#   docker compose exec postgres psql --username postgres
psql --set ON_ERROR_STOP=1 --username "${POSTGRES_USER:-postgres}" --dbname postgres <<'SQL'
\getenv password POSTGRES_PASSWORD
CREATE ROLE repomemo LOGIN PASSWORD :'password';
CREATE DATABASE repomemo OWNER repomemo ENCODING 'UTF8' TEMPLATE template0;
ALTER ROLE CURRENT_USER PASSWORD NULL;
SQL
