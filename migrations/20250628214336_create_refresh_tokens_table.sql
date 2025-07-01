CREATE TABLE refresh_tokens (
    id SERIAL PRIMARY KEY,
    token VARCHAR NOT NULL,
    jti VARCHAR NOT NULL,
    exp TIMESTAMPTZ NOT NULL,
    device_id BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX index_refresh_tokens_on_device_id ON refresh_tokens (device_id);
CREATE INDEX index_refresh_tokens_on_exp ON refresh_tokens (exp);
CREATE INDEX index_refresh_tokens_on_token_and_device_id ON refresh_tokens (token, device_id);
CREATE UNIQUE INDEX index_refresh_tokens_on_token ON refresh_tokens (token);

ALTER TABLE refresh_tokens 
ADD CONSTRAINT fk_refresh_tokens_device_id 
FOREIGN KEY (device_id) REFERENCES devices (id);
