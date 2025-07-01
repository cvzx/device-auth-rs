CREATE TABLE blacklisted_tokens (
    id SERIAL PRIMARY KEY,
    jti VARCHAR NOT NULL,
    device_id BIGINT NOT NULL,
    exp TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    effective_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX index_blacklisted_tokens_on_device_id ON blacklisted_tokens (device_id);
CREATE INDEX index_blacklisted_tokens_on_effective_at ON blacklisted_tokens (effective_at);
CREATE INDEX index_blacklisted_tokens_on_exp ON blacklisted_tokens (exp);
CREATE UNIQUE INDEX index_blacklisted_tokens_on_jti ON blacklisted_tokens (jti);

ALTER TABLE blacklisted_tokens 
ADD CONSTRAINT fk_blacklisted_tokens_device_id 
FOREIGN KEY (device_id) REFERENCES devices (id);

