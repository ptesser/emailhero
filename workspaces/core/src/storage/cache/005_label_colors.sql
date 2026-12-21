-- As Gmail gives them, as #rrggbb; NULL when the user chose none.
ALTER TABLE labels ADD COLUMN background_color TEXT;
ALTER TABLE labels ADD COLUMN text_color TEXT;
