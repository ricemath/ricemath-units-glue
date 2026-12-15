--  Test code: reads a fixture file of tests/fixtures/ (tab separated, # comment lines).
--  A bad row raises Bad_Row with a message that names the line.

package Fixture_Reader is
   Bad_Row : exception;

   --  Number of data rows (the column line and the comment lines do not count).
   --  Every row must have as many tab fields as the column line.
   function Row_Count (Path : String) return Natural;

   --  Number of fields of a text split at tabs.
   function Field_Count (Line : String) return Positive;

   --  Field N (from 1) of a tab separated line; empty text if absent.
   function Field (Line : String; N : Positive) return String;

   --  The data row I (from 1) of the file, as one line.
   function Row (Path : String; I : Positive) return String;

   --  A fixture number: "NaN", "inf", "-inf" and "-" (gives NaN) are accepted.
   function To_Number (S : String) return Long_Float;
end Fixture_Reader;
