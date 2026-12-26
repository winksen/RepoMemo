-- The sheets of a workbook kept as tables (V0.14.18), beside their passages: the columns with what they hold, and the rows after
-- the header, both as JSON. They are replaced each time the file is indexed.
CREATE TABLE artifact_tables (
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  position BIGINT NOT NULL,
  name TEXT NOT NULL,
  columns_json TEXT NOT NULL,
  rows_json TEXT NOT NULL,
  PRIMARY KEY (artifact_id, position)
);
