-- TODO: Can be removed if move blacklisted tokens to redis
CREATE TABLE blacklisted_tokens (
    id BIGSERIAL PRIMARY KEY,
    jti TEXT NOT NULL,
    device_id BIGINT NOT NULL,
    exp TIMESTAMP NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    effective_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX index_blacklisted_tokens_on_device_id ON blacklisted_tokens (device_id);
CREATE INDEX index_blacklisted_tokens_on_effective_at ON blacklisted_tokens (effective_at);
CREATE INDEX index_blacklisted_tokens_on_exp ON blacklisted_tokens (exp);
CREATE UNIQUE INDEX index_blacklisted_tokens_on_jti ON blacklisted_tokens (jti);

ALTER TABLE blacklisted_tokens 
ADD CONSTRAINT blacklisted_tokens_device_id_fk 
FOREIGN KEY (device_id) REFERENCES devices (id);
