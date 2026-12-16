-- The PostgreSQL form of migration 0130.
-- A person's time zone (V0.11.423): an IANA name such as `Europe/Paris`, taken from the browser at sign-in while none is
-- stored and changed in Profile. "Today" in due reminders and My work is counted in it (V0.11.424); none means UTC.
ALTER TABLE users ADD COLUMN time_zone TEXT;
