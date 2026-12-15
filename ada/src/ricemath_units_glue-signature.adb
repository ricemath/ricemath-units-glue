package body Ricemath_Units_Glue.Signature is
   procedure Arguments
     (Krate, Func, Variant : String;
      First, Last          : out Natural;
      Status               : out Error)
   is
      Has_Krate, Has_Func : Boolean := False;
   begin
      First := 0;
      Last := 0;
      for I in Data.Table'Range loop
         declare
            Row : constant Argument := Data.Table (I);
         begin
            if Image (Row.Krate) = Krate then
               Has_Krate := True;
               if Image (Row.Func) = Func then
                  Has_Func := True;
                  if Image (Row.Variant) = Variant then
                     if First = 0 then
                        First := I;
                     end if;
                     Last := I;
                  end if;
               end if;
            end if;
         end;
      end loop;
      Status :=
        (if not Has_Krate
         then Invalid ("krate", "not in the signature table")
         elsif not Has_Func
         then Invalid ("function", "not in the signature table")
         elsif First = 0
         then Invalid ("variant", "not in the signature table")
         else (Kind => Ok));
   end Arguments;
   procedure Find_Argument
     (Krate, Func, Variant, Name : String;
      Index                      : out Natural;
      Status                     : out Error)
   is
      First, Last : Natural;
   begin
      Index := 0;
      Arguments (Krate, Func, Variant, First, Last, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in First .. Last loop
         if Image (Data.Table (I).Name) = Name then
            Index := I;
            return;
         end if;
      end loop;
      Status := Invalid ("name", "not in the signature table");
   end Find_Argument;
   procedure Check_Argument
     (Arg    : Argument;
      U      : A.Unit;
      Value  : out A.Conversion_Map;
      Status : out Error) is
   begin
      A.Conversion (U, Arg.Value, Value, Status);
   end Check_Argument;
end Ricemath_Units_Glue.Signature;
