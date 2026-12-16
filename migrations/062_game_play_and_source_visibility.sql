-- Whether a listing's files can be browsed on the marketplace.
--
-- The Files view (tree, viewer, raw files, per-file list) is open to anyone
-- for a free listing. That is the point for a plugin or a shader, and the
-- opposite of what most game developers want: a game is a product, not a
-- source drop. Games start hidden; the developer ticks a box to open them.
-- READMEs and licences stay public either way, and buyers can still download
-- what they paid for. The creator always sees their own files.
ALTER TABLE assets ADD COLUMN IF NOT EXISTS show_source BOOLEAN NOT NULL DEFAULT true;
UPDATE assets SET show_source = false WHERE category = 'games';
