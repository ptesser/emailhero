-- The position in the palette of the UI, which has a light and a dark version of each colour.
ALTER TABLE tags ADD COLUMN color INTEGER NOT NULL DEFAULT 0 CHECK (color BETWEEN 0 AND 7);
