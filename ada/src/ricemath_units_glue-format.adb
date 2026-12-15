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
      Written : Text := To_Text ("");
   begin
      Last := 0;
      for I in D'Range loop
         if D (I) /= 0 then
            Written :=
              To_Text
                (Image (Written)
                 & (if Written.Length = 0 then "" else "*")
                 & Image (Symbols (I))
                 & (if D (I) = 1
                    then ""
                    else
                      "^"
                      & Ada.Strings.Fixed.Trim
                          (D (I)'Image, Ada.Strings.Both)));
         end if;
      end loop;
      if Written.Length = 0 then
         Written := To_Text ("1");
      end if;
      if Buf'Length < Written.Length then
         Status := Invalid ("buf", "is too short for the text");
      else
         Buf (Buf'First .. Buf'First + (Written.Length - 1)) :=
           Image (Written);
         Last := Written.Length;
         Status := (Kind => Ok);
      end if;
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
