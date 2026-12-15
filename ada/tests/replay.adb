with Fixture_Reader; use Fixture_Reader;

package body Replay is
   function Bound (Eps, Tiny, Scale, K : Long_Float) return Long_Float is
   begin
      return K * (Eps * Scale + Tiny);
   end Bound;

   function Within (Y, Want, Bound : Long_Float) return Boolean is
   begin
      return abs (Y - Want) <= Bound;
   end Within;

   function Row_Ok (Row : String; Y, Eps, Tiny : Long_Float) return Boolean is
      O : constant Long_Float := To_Number (Field (Row, 5));
      B : constant Long_Float :=
        Bound (Eps, Tiny, To_Number (Field (Row, 6)), To_Number (Field (Row, 7)));
      X_Text : constant String := Field (Row, 8);
   begin
      if not Within (Y, O, B) then
         return False;
      end if;
      if X_Text /= "-" then
         declare
            X : constant Long_Float := To_Number (X_Text);
         begin
            return Within (Y, X, B + abs (X - O));
         end;
      end if;
      return True;
   end Row_Ok;
end Replay;
