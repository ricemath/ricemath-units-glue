with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Units_Glue.Convert;
with Ricemath_Units_Glue.Parse;

package body Ricemath_Units_Glue.Whole_Task is
   package C is new Ricemath_Units_Glue.Convert (A);
   package P is new Ricemath_Units_Glue.Parse (A);
   function Cast is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Single is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function Nan return Real
   is (if Real'Machine_Mantissa = 24
       then Real (Single (16#7fc0_0000#))
       else Real (Cast (16#7ff8_0000_0000_0000#)));
   procedure Convert_Table
     (Input      : Values;
      From_Units : Texts;
      To_Unit    : String;
      Output     : in out Values;
      Row_Errors : in out Errors;
      Summary    : in out Table_Summary;
      Status     : out Error)
   is
      Target, Source : A.Unit;
      E              : Error;
      Result         : Real;
      Reason         : constant String := "must have the length of values";
   begin
      if From_Units'Length /= Input'Length then
         Status := Invalid ("from_units", Reason);
         return;
      end if;
      P.Parse_Unit (To_Unit, Target, Status);
      if Status.Kind /= Ok then
         return;
      elsif Output'Length /= Input'Length then
         Status := Invalid ("out", Reason);
         return;
      elsif Row_Errors'Length /= Input'Length then
         Status := Invalid ("errors", Reason);
         return;
      end if;
      Summary := (Dims => Target.Dims, others => <>);
      for I in 1 .. Input'Length loop
         P.Parse_Unit
           (Image (From_Units (From_Units'First + I - 1)), Source, E);
         if E.Kind = Ok then
            C.Convert (Input (Input'First + I - 1), Source, Target, Result, E);
         end if;
         Row_Errors (Row_Errors'First + I - 1) := E;
         if E.Kind = Ok then
            Output (Output'First + I - 1) := Result;
            Summary.Converted := Summary.Converted + 1;
         else
            Output (Output'First + I - 1) := Nan;
            Summary.Failed := Summary.Failed + 1;
            if not Summary.Has_First_Failed then
               Summary.Has_First_Failed := True;
               Summary.First_Failed := I - 1;
            end if;
         end if;
      end loop;
   end Convert_Table;
end Ricemath_Units_Glue.Whole_Task;
