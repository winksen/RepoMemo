-- The PostgreSQL form of migration 0122. The keyword index itself is added with the PostgreSQL search.
ALTER TABLE chunks ADD COLUMN context TEXT;
