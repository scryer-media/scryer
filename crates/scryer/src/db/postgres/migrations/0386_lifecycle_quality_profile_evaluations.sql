-- A title filled by more than one quality profile is evaluated by a lifecycle
-- rule once as a whole and once for each of its quality profiles. Candidates,
-- their action runs and their terminal memberships record which evaluation
-- they belong to: '' is the title's main quality profile, which is also the
-- only evaluation of a title with no added quality profile, so every row
-- written before reads as that one.
ALTER TABLE lifecycle_candidates ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
ALTER TABLE lifecycle_action_runs ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
ALTER TABLE lifecycle_sequence_terminal_memberships
    ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';

-- One active candidate per rule, subject and evaluation.
DROP INDEX idx_lifecycle_candidates_active_subject;
CREATE UNIQUE INDEX idx_lifecycle_candidates_active_subject
    ON lifecycle_candidates(rule_set_id, subject_kind, subject_id, profile_slot)
    WHERE state NOT IN ('succeeded', 'failed', 'canceled', 'excluded');

-- One latched membership per rule revision, subject and evaluation.
DROP INDEX idx_lifecycle_sequence_terminal_memberships_active;
CREATE UNIQUE INDEX idx_lifecycle_sequence_terminal_memberships_active
    ON lifecycle_sequence_terminal_memberships(
        rule_set_id, revision_number, subject_kind, subject_id, profile_slot)
    WHERE released_at IS NULL;
