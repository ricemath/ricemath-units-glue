package body Ricemath_Units_Glue.Lookup is
   use type A.Int128;
   procedure Find_Prefix
     (Symbol : String; Value : out Prefix; Status : out Error) is
   begin
      Value := Prefixes (1);
      for P of Prefixes when Image (P.Symbol) = Symbol loop
         Value := P;
         Status := (Kind => Ok);
         return;
      end loop;
      Status := (Unknown_Unit, 0);
   end Find_Prefix;
   procedure Find_Unit
     (Symbol : String; Value : out A.Unit; Status : out Error)
   is
      Scale : A.Unit := A.One;
      S     : constant String (1 .. Symbol'Length) := Symbol;
   begin
      Value := A.One;
      for Row of Units when Image (Row.Symbol) = S loop
         Value := Row.Value;
         Status := (Kind => Ok);
         return;
      end loop;
      --  Exact symbols have already won. The table puts da before d.
      for P of
        Prefixes
        when S'Length > P.Symbol.Length
        and then S (1 .. P.Symbol.Length) = Image (P.Symbol)
      loop
         for Row of
           Units
           when Image (Row.Symbol) = S (P.Symbol.Length + 1 .. S'Last)
         loop
            if not Row.Prefixable then
               Status := (Prefix_Not_Allowed, 0);
               return;
            end if;
            Scale.Factor :=
              (if P.Exponent >= 0
               then A.Rational'(10**P.Exponent, 1)
               else A.Rational'(1, 10**(-P.Exponent)));
            A.Product (Scale, Row.Value, Value, Status);
            return;
         end loop;
      end loop;
      Status := (Unknown_Unit, 0);
   end Find_Unit;
end Ricemath_Units_Glue.Lookup;
