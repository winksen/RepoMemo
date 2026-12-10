-- The PostgreSQL form of migration 0120.
-- The optional lock of the personal edition (V0.11.254): with it on, the device secret signs nobody in without the owner's
-- password as well.
ALTER TABLE local_device_secrets ADD COLUMN password_lock BIGINT NOT NULL DEFAULT 0;
