-- Forward fix that undoes 202612240001, if it must go: ship this as a new migration.
-- It gives back the schema of 202612190001, which the versions before 202612240001
-- read. Every row stays.
DROP RULE workspace_invitations_claim_usable_only ON workspace_invitations;
DROP VIEW workspace_invitations;
DROP TRIGGER workspace_invitation_legacy_reinvite ON workspace_invitation_records;
DROP FUNCTION workspace_invitation_legacy_reinvite();
ALTER TABLE workspace_invitation_records RENAME TO workspace_invitations;
