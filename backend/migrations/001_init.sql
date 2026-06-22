CREATE TABLE IF NOT EXISTS admin_credentials (
    id INTEGER PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS proxy_users (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL,
    note TEXT,
    allow_private_ip INTEGER NOT NULL DEFAULT 0,
    allow_loopback_ip INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS server_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    server_address TEXT NOT NULL DEFAULT '',
    profile_name TEXT NOT NULL DEFAULT 'default',
    port_bindings TEXT NOT NULL DEFAULT '[]',
    mtu INTEGER NOT NULL DEFAULT 1400,
    multiplexing TEXT NOT NULL DEFAULT 'MULTIPLEXING_LOW',
    handshake_mode TEXT NOT NULL DEFAULT 'HANDSHAKE_STANDARD',
    logging_level TEXT NOT NULL DEFAULT 'INFO',
    last_mita_applied_at TEXT,
    last_mita_apply_status TEXT
);

INSERT OR IGNORE INTO server_settings (id) VALUES (1);
