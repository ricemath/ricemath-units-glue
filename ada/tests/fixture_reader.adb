with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Fixture_Reader is
   use Ada.Text_IO;

   Tab : constant Character := Character'Val (9);

   function Field_Count (Line : String) return Positive is
      N : Positive := 1;
   begin
      for C of Line loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Field_Count;

   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Index : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Index = N then
               return Line (First .. I - 1);
            end if;
            Index := Index + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Index = N then Line (First .. Line'Last) else "");
   end Field;

   --  Reads the file; Want = 0 counts rows, else returns row Want in Found.
   procedure Scan (Path : String; Want : Natural; Count : out Natural; Found : out Unbounded_String)
   is
      F        : File_Type;
      Line_No  : Natural := 0;
      Columns  : Natural := 0;
   begin
      Count := 0;
      Found := Null_Unbounded_String;
      Open (F, In_File, Path);
      while not End_Of_File (F) loop
         declare
            Text : constant String := Get_Line (F);
         begin
            Line_No := Line_No + 1;
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif Columns = 0 then
               Columns := Field_Count (Text);
            else
               if Field_Count (Text) /= Columns then
                  raise Bad_Row with
                    Path & " line" & Line_No'Image & ": got"
                    & Field_Count (Text)'Image & " fields, want" & Columns'Image;
               end if;
               Count := Count + 1;
               if Count = Want then
                  Found := To_Unbounded_String (Text);
               end if;
            end if;
         end;
      end loop;
      Close (F);
   exception
      when others =>
         if Is_Open (F) then
            Close (F);
         end if;
         raise;
   end Scan;

   function Row_Count (Path : String) return Natural is
      N : Natural;
      U : Unbounded_String;
   begin
      Scan (Path, 0, N, U);
      return N;
   end Row_Count;

   function Row (Path : String; I : Positive) return String is
      N : Natural;
      U : Unbounded_String;
   begin
      Scan (Path, I, N, U);
      if I > N then
         raise Bad_Row with Path & ": no row" & I'Image;
      end if;
      return To_String (U);
   end Row;

   function From_Bits is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function To_Number (S : String) return Long_Float is
   begin
      if S = "-" or else S = "NaN" or else S = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif S = "inf" or else S = "+inf" or else S = "Infinity" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif S = "-inf" or else S = "-Infinity" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      else
         return Long_Float'Value (S);
      end if;
   exception
      when Constraint_Error =>
         raise Bad_Row with "bad number " & S;
   end To_Number;
end Fixture_Reader;
