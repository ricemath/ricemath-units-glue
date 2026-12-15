with Ada.Strings.Fixed;
with Ricemath_Units_Glue.Lookup;

package body Ricemath_Units_Glue.Format is
   package Table is new Ricemath_Units_Glue.Lookup (A);
   procedure Format_Base
     (D      : Dimension;
      Buf    : in out String;
      Last   : out Natural;
      Status : out Error)
   is
      Symbols : constant array (1 .. Base_Count) of Text :=
        [To_Text ("kg"),
         To_Text ("m"),
         To_Text ("s"),
         To_Text ("A"),
         To_Text ("K"),
         To_Text ("mol"),
         To_Text ("cd")];
      Scratch : String (1 .. Max_Text);
      N       : Natural := 0;
      procedure Append (S : String) is
      begin
         Scratch (N + 1 .. N + S'Length) := S;
         N := N + S'Length;
      end Append;
   begin
      Last := 0;
      for I in D'Range loop
         if D (I) /= 0 then
            if N /= 0 then
               Append ("*");
            end if;
            Append (Image (Symbols (I)));
            if D (I) /= 1 then
               Append
                 ("^"
                  & Ada.Strings.Fixed.Trim (D (I)'Image, Ada.Strings.Both));
            end if;
         end if;
      end loop;
      if N = 0 then
         Append ("1");
      end if;
      if Buf'Length < N then
         Status := Invalid ("buf", "is too short for the text");
         return;
      end if;
      Buf (Buf'First .. Buf'First + (N - 1)) := Scratch (1 .. N);
      Last := N;
      Status := (Kind => Ok);
   end Format_Base;
   procedure Symbol_Of (U : A.Unit; Value : out Text; Status : out Error) is
      use type A.Unit;
   begin
      Value := To_Text ("");
      for Row of Table.Units loop
         if Row.Value = U then
            Value := Row.Symbol;
            Status := (Kind => Ok);
            return;
         end if;
      end loop;
      Status := Invalid ("u", "no unit of the table is equal");
   end Symbol_Of;
end Ricemath_Units_Glue.Format;
