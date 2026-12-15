with Ricemath_Units_Glue.Float_Ops;

package body Ricemath_Units_Glue.Convert is
   package Ops is new Ricemath_Units_Glue.Float_Ops (Real);
   procedure Convert
     (Value : Real; From, To : Unit; Result : out Real; Status : out Error)
   is
      C        : Conversion_Map;
      R, Z, Pi : Real;
   begin
      Result := 0.0;
      if not Ops.Is_Finite (Value) then
         Status := Invalid ("value", "must be finite");
         return;
      end if;
      Conversion (From, To, C, Status);
      if Status.Kind = Ok then
         Factor_Value ((One with delta Factor => C.Ratio), R, Status);
      end if;
      if Status.Kind = Ok and then C.Pi /= 0 then
         if Ops.Pi_Power (C.Pi, Pi) then
            R := R * Pi;
         else
            R := 0.0;
         end if;
         if not Ops.Is_Finite (R) or else R < Ops.Tiny then
            Status := Not_Finite;
         end if;
      end if;
      if Status.Kind = Ok then
         Factor_Value ((One with delta Factor => C.Zero), Z, Status);
         if Status.Kind = Ok then
            Result := (Value - Z) * R;
            if not Ops.Is_Finite (Result) then
               Status := Not_Finite;
            end if;
         end if;
      end if;
   exception
      when Constraint_Error =>
         Status := Not_Finite;
   end Convert;
end Ricemath_Units_Glue.Convert;
