INSERT INTO devices (
    brand,
    brand_model,
    device_uuid,
    serial_number,
    ethernet_mac_address,
    wifi_mac_address,
    device_id,
    consumer_id,
    country_code,
    firmware,
    ifa,
    ifa_type,
    iab_tc,
    consent_string,
    new_user,
    lma,
    allow_refresh,
    current_sign_in_at,
    last_sign_in_at,
    current_sign_in_ip,
    last_sign_in_ip,
    updated_at
)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $18, $19, $19, NOW())
ON CONFLICT (device_uuid)
DO UPDATE SET
    brand                = EXCLUDED.brand,
    brand_model          = EXCLUDED.brand_model,
    serial_number        = EXCLUDED.serial_number,
    ethernet_mac_address = EXCLUDED.ethernet_mac_address,
    wifi_mac_address     = EXCLUDED.wifi_mac_address,
    device_id            = EXCLUDED.device_id,
    consumer_id          = EXCLUDED.consumer_id,
    country_code         = EXCLUDED.country_code,
    firmware             = EXCLUDED.firmware,
    ifa                  = EXCLUDED.ifa,
    ifa_type             = EXCLUDED.ifa_type,
    iab_tc               = EXCLUDED.iab_tc,
    consent_string       = EXCLUDED.consent_string,
    new_user             = EXCLUDED.new_user,
    lma                  = EXCLUDED.lma,
    allow_refresh        = EXCLUDED.allow_refresh,

    -- Implementation shift login
    last_sign_in_at      = devices.current_sign_in_at,
    current_sign_in_at   = EXCLUDED.current_sign_in_at,
    last_sign_in_ip      = devices.current_sign_in_ip,
    current_sign_in_ip   = EXCLUDED.current_sign_in_ip
RETURNING *;
