-- The devices paired with an instance that an app runs on a phone or TV.
-- A device is paired by entering the code on that app's screen, and acts as
-- the account in `user_id` until its row is removed: every request from a
-- paired device checks that its row is still here. `browser` and `platform`
-- are codes, read from the device's own description when it paired, for a
-- label in the list of devices.
CREATE TABLE paired_devices (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    browser TEXT NOT NULL,
    platform TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- The list of devices, newest first.
CREATE INDEX idx_paired_devices_created
    ON paired_devices(created_at DESC, id);

CREATE INDEX idx_paired_devices_user
    ON paired_devices(user_id);
