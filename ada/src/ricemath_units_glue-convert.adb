with Ricemath_Units_Glue.Float_Ops;

package body Ricemath_Units_Glue.Convert is
   use A;
   package Ops is new Ricemath_Units_Glue.Float_Ops (Real);
   procedure Convert
     (Value : Real; From, To : Unit; Result : out Real; Status : out Error)
   is
      C        : Conversion_Map;
      R, Z, Pi : Real;
      U        : Unit := One;
   begin
      Result := 0.0;
      if not Ops.Is_Finite (Value) then
         Status := Invalid ("value", "must be finite");
         return;
      end if;
      Conversion (From, To, C, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      U.Factor := C.Ratio;
      Factor_Value (U, R, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      if C.Pi /= 0 then
         if not Ops.Pi_Power (C.Pi, Pi) then
            Status := Not_Finite;
            return;
         end if;
         R := R * Pi;
         if not Ops.Is_Finite (R) or else R < Ops.Tiny then
            Status := Not_Finite;
            return;
         end if;
      end if;
      U.Factor := C.Zero;
      Factor_Value (U, Z, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Result := (Value - Z) * R;
      if not Ops.Is_Finite (Result) then
         Status := Not_Finite;
      end if;
   exception
      when Constraint_Error =>
         Status := Not_Finite;
   end Convert;
   procedure Convert_Exact
     (Value    : Rational;
      From, To : Unit;
      Result   : out Rational;
      Status   : out Error)
   is
      C          : Conversion_Map;
      Difference : Rational;
   begin
      Result := (0, 1);
      Conversion (From, To, C, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      if C.Pi /= 0 then
         Status :=
           (No_Value,
            To_Text ("the conversion contains a nonzero power of pi"));
         return;
      end if;
      Rational_Subtract (Value, C.Zero, Difference, Status);
      if Status.Kind = Ok then
         Rational_Multiply (Difference, C.Ratio, Result, Status);
      end if;
   end Convert_Exact;
end Ricemath_Units_Glue.Convert;
