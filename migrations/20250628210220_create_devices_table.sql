CREATE EXTENSION IF NOT EXISTS "plpgsql";

CREATE TABLE devices (
    id BIGSERIAL PRIMARY KEY,
    brand TEXT NOT NULL,
    brand_model TEXT NOT NULL,
    device_uuid TEXT NOT NULL,
    serial_number TEXT NOT NULL,
    ethernet_mac_address TEXT NOT NULL,
    wifi_mac_address TEXT,
    current_sign_in_at TIMESTAMP,
    last_sign_in_at TIMESTAMP,
    current_sign_in_ip TEXT,
    last_sign_in_ip TEXT,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    device_id TEXT,
    consumer_id TEXT,
    country_code TEXT,
    firmware TEXT,
    ifa TEXT,
    ifa_type TEXT,
    iab_tc TEXT,
    consent_string TEXT,
    new_user BOOLEAN DEFAULT FALSE,
    lma BOOLEAN DEFAULT FALSE,
    allow_refresh BOOLEAN DEFAULT TRUE
);

CREATE UNIQUE INDEX index_devices_on_device_uuid ON devices (device_uuid);
