-- Why a destination refused, as a stable reason code beside its cooldown,
-- such as Prowlarr reporting that it has disabled the indexer. NULL when the
-- wait has no known reason.
ALTER TABLE upstream_destination_cooldowns ADD COLUMN reason_code TEXT;
