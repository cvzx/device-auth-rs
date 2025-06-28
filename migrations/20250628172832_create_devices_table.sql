-- Add up migration script here
CREATE TABLE devices (
    id SERIAL PRIMARY KEY,
    brand VARCHAR NOT NULL,
    brand_model VARCHAR NOT NULL,
    device_uuid VARCHAR NOT NULL,
    serial_number VARCHAR NOT NULL,
    ethernet_mac_address VARCHAR NOT NULL,
    wifi_mac_address VARCHAR,
    current_sign_in_at TIMESTAMPTZ,
    last_sign_in_at TIMESTAMPTZ,
    current_sign_in_ip VARCHAR,
    last_sign_in_ip VARCHAR,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    device_id VARCHAR,
    consumer_id VARCHAR,
    country_code VARCHAR,
    firmware VARCHAR,
    ifa VARCHAR,
    ifa_type VARCHAR,
    iab_tc VARCHAR,
    consent_string VARCHAR,
    new_user BOOLEAN NOT NULL DEFAULT FALSE,
    lma BOOLEAN NOT NULL DEFAULT FALSE,
    allow_refresh BOOLEAN NOT NULL DEFAULT TRUE
);

-- Create unique index on device_uuid
CREATE UNIQUE INDEX index_devices_on_device_uuid ON devices (device_uuid);

-- Add down migration script here
DROP TABLE IF EXISTS devices CASCADE;
