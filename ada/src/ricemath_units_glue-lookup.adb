package body Ricemath_Units_Glue.Lookup is
   use type A.Int128;
   procedure Find_Prefix
     (Symbol : String; Value : out Prefix; Status : out Error) is
   begin
      Value := Prefixes (1);
      for P of Prefixes loop
         if Image (P.Symbol) = Symbol then
            Value := P;
            Status := (Kind => Ok);
            return;
         end if;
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
      for Row of Units loop
         if Image (Row.Symbol) = S then
            Value := Row.Value;
            Status := (Kind => Ok);
            return;
         end if;
      end loop;
      for Pass in 1 .. 2 loop
         for P of Prefixes loop
            declare
               N : constant Natural := P.Symbol.Length;
            begin
               if (Image (P.Symbol) = "da") = (Pass = 1)
                 and then S'Length > N
                 and then S (1 .. N) = Image (P.Symbol)
               then
                  for Row of Units loop
                     if Image (Row.Symbol) = S (N + 1 .. S'Last) then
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
                     end if;
                  end loop;
               end if;
            end;
         end loop;
      end loop;
      Status := (Unknown_Unit, 0);
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Find_Unit;
end Ricemath_Units_Glue.Lookup;
