-- Packs an operator uninstalled on purpose. Startup installs the bundled
-- scoring pack only while it has no installation and no row here, so an
-- uninstall survives a restart. Installing the pack again removes its row.
-- One row per pack id at most.
CREATE TABLE rule_pack_dismissals (
    pack_id TEXT PRIMARY KEY NOT NULL
);
