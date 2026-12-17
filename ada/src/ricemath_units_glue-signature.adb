package body Ricemath_Units_Glue.Signature is
   procedure Arguments
     (Krate, Func, Variant : String;
      First, Last          : out Natural;
      Status               : out Error)
   is
      Has_Krate : constant Boolean :=
        (for some Row of Data.Table => Image (Row.Krate) = Krate);
      Has_Func  : constant Boolean :=
        (for some Row of Data.Table =>
           Image (Row.Krate) = Krate and then Image (Row.Func) = Func);
   begin
      First := 0;
      Last := 0;
      for I in
        Data.Table'Range
        when Image (Data.Table (I).Krate) = Krate
        and then Image (Data.Table (I).Func) = Func
        and then Image (Data.Table (I).Variant) = Variant
      loop
         if First = 0 then
            First := I;
         end if;
         Last := I;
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
      for I in First .. Last when Image (Data.Table (I).Name) = Name loop
         Index := I;
         return;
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
