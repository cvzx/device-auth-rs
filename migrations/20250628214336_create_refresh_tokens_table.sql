CREATE TABLE refresh_tokens (
    id BIGSERIAL PRIMARY KEY,
    token TEXT NOT NULL,
    jti TEXT NOT NULL,
    exp TIMESTAMP NOT NULL,
    device_id BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL
);

CREATE INDEX index_refresh_tokens_on_device_id ON refresh_tokens (device_id);
CREATE INDEX index_refresh_tokens_on_exp ON refresh_tokens (exp);
CREATE INDEX index_refresh_tokens_on_token_and_device_id ON refresh_tokens (token, device_id);
CREATE UNIQUE INDEX index_refresh_tokens_on_token ON refresh_tokens (token);

ALTER TABLE refresh_tokens 
ADD CONSTRAINT refresh_tokens_device_id_fk 
FOREIGN KEY (device_id) REFERENCES devices (id);
