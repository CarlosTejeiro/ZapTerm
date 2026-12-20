-- 030: sharper built-in highlight rules.
--
-- * Log levels in capitals: ERROR / ERR and WARN / WARNING (application and
--   journal logs), which the built-in rules missed.
-- * Interface states in capitals or capitalised: `state UP` / `state DOWN`
--   (`ip addr`), `Up 2 hours` (docker ps).
-- * An IPv4 address keeps its prefix length (10.0.0.1/24), as IPv6 already
--   did.
-- * A full ISO 8601 timestamp (2026-12-20T08:10:11.123Z) is one match; the
--   Date and Time rules only caught a piece of it.
-- * Counters at zero ("0 input errors", "errors 0") are muted instead of red,
--   so the ones that are not zero stand out.
--
-- Each existing rule is changed only where it still has the pattern it was
-- shipped with: a rule the user edited, or deleted, is left alone. New rules
-- are added only when no rule has the same pattern, so running this again
-- (a restored backup, a synced device) never duplicates anything.

UPDATE highlight_rules SET pattern = '\b(?:[Ee]rror|ERR(?:OR)?)\b'
 WHERE pattern = '\b[Ee]rror\b' AND is_regex = 1;

UPDATE highlight_rules SET pattern = '\b(?:[Ww]arning|WARN(?:ING)?)\b'
 WHERE pattern = '\b[Ww]arning\b' AND is_regex = 1;

UPDATE highlight_rules SET pattern = '\b(?:[Dd]own|DOWN)\b'
 WHERE pattern = '\bdown\b' AND is_regex = 1;

UPDATE highlight_rules SET pattern = '\b(?:[Uu]p|UP)\b'
 WHERE pattern = '\bup\b' AND is_regex = 1;

UPDATE highlight_rules SET pattern = '\b(?:\d{1,3}\.){3}\d{1,3}(?:/\d{1,2})?\b'
 WHERE pattern = '\b(?:\d{1,3}\.){3}\d{1,3}\b' AND is_regex = 1;

-- A new rule must come before the rule it refines (the first rule in
-- sort_order wins where two overlap): the timestamp before Date and Time,
-- the zero counters before "Status: bad". Each goes at the position of the
-- first of those rules, and everything from there moves down one; when the
-- user removed them, it goes at the end.
CREATE TEMP TABLE new_rules (
    pos      INTEGER PRIMARY KEY,
    name     TEXT NOT NULL,
    pattern  TEXT NOT NULL,
    fg_color TEXT NOT NULL,
    at       INTEGER
);

INSERT INTO new_rules (pos, name, pattern, fg_color, at) VALUES
    (1, 'Timestamp (ISO 8601)',
        '\b\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])[T ](?:[01]\d|2[0-3]):[0-5]\d(?::[0-5]\d(?:[.,]\d{1,9})?)?(?:Z|[+-](?:[01]\d|2[0-3]):?[0-5]\d)?',
        '#fdba74',
        (SELECT MIN(sort_order) FROM highlight_rules
          WHERE is_regex = 1 AND pattern IN (
            '\b(?:\d{4}[-/](?:0[1-9]|1[0-2])[-/](?:0[1-9]|[12]\d|3[01])|(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+(?:[12]\d|3[01]|0?[1-9]))\b',
            '\b(?:[01]\d|2[0-3]):[0-5]\d(?::[0-5]\d(?:[.,]\d{1,6})?)?\b'))),
    (2, 'Zero counter',
        '\b0\s+(?:input\s+|output\s+)?(?:errors|drops|dropped|discards|collisions|failures|resets)\b|\b(?:errors|dropped|drops|discards|collisions)\s+0\b',
        '#94a3b8',
        (SELECT MIN(sort_order) FROM highlight_rules
          WHERE name = 'Status: bad' OR (is_regex = 1 AND pattern LIKE '(?i)\b(?:errors|err-disabled|%')));

-- Skip what is already there.
DELETE FROM new_rules
 WHERE pattern IN (SELECT pattern FROM highlight_rules);

-- One at a time, in order, so the second sees the room made by the first.
UPDATE highlight_rules SET sort_order = sort_order + 1
 WHERE sort_order >= (SELECT at FROM new_rules WHERE pos = 1)
   AND EXISTS (SELECT 1 FROM new_rules WHERE pos = 1 AND at IS NOT NULL);
UPDATE new_rules SET at = at + 1
 WHERE pos = 2 AND at >= (SELECT at FROM new_rules WHERE pos = 1);
INSERT INTO highlight_rules (name, pattern, is_regex, fg_color, bold, underline, sort_order)
SELECT name, pattern, 1, fg_color, 0, 0,
       COALESCE(at, (SELECT COALESCE(MAX(sort_order), 0) + 1 FROM highlight_rules))
  FROM new_rules WHERE pos = 1;

UPDATE highlight_rules SET sort_order = sort_order + 1
 WHERE sort_order >= (SELECT at FROM new_rules WHERE pos = 2)
   AND EXISTS (SELECT 1 FROM new_rules WHERE pos = 2 AND at IS NOT NULL);
INSERT INTO highlight_rules (name, pattern, is_regex, fg_color, bold, underline, sort_order)
SELECT name, pattern, 1, fg_color, 0, 0,
       COALESCE(at, (SELECT COALESCE(MAX(sort_order), 0) + 1 FROM highlight_rules))
  FROM new_rules WHERE pos = 2;

DROP TABLE new_rules;

INSERT OR IGNORE INTO schema_version (version) VALUES (30);
