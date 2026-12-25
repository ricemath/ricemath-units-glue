with Ricemath_Units_Glue.Float_Ops;

package body Ricemath_Units_Glue.Convert is
   package Ops is new Ricemath_Units_Glue.Float_Ops (Real);

   --  The plain conversion; Ratio is the rounded ratio with its power of pi.
   procedure Compute
     (Value    : Real;
      From, To : Unit;
      Result   : out Real;
      Ratio    : out Real;
      Status   : out Error)
   is
      C        : Conversion_Map;
      R, Z, Pi : Real;
   begin
      Result := 0.0;
      Ratio := 0.0;
      if not Ops.Is_Finite (Value) then
         Status := Invalid ("value", "must be finite");
         return;
      end if;
      Conversion (From, To, C, Status);
      if Status.Kind = Ok then
         Factor_Value ((One with delta Factor => C.Ratio), R, Status);
      end if;
      if Status.Kind = Ok and then C.Pi /= 0 then
         if not Ops.Pi_Power (C.Pi, Pi) then
            R := 0.0;
         end if;
         R := R * Pi;
         if not Ops.Is_Finite (R) or else R < Ops.Tiny then
            Status := Not_Finite;
         end if;
      end if;
      if Status.Kind = Ok then
         Factor_Value ((One with delta Factor => C.Zero), Z, Status);
         if Status.Kind = Ok then
            Result := (Value - Z) * R;
            Ratio := R;
            if not Ops.Is_Finite (Result) then
               Status := Not_Finite;
            end if;
         end if;
      end if;
   exception
      when Constraint_Error =>
         Status := Not_Finite;
   end Compute;

   procedure Convert
     (Value : Real; From, To : Unit; Result : out Real; Status : out Error)
   is
      Ratio : Real;
   begin
      Compute (Value, From, To, Result, Ratio, Status);
   end Convert;

   procedure Convert
     (Value    : Measured;
      From, To : Unit;
      Result   : out Measured;
      Status   : out Error)
   is
      Ratio : Real;
   begin
      Result := (Value => 0.0, Std_Dev => 0.0);
      if not Ops.Is_Finite (Value.Std_Dev) then
         Status := Invalid ("std_dev", "must be finite");
         return;
      elsif Value.Std_Dev < 0.0 then
         Status := Invalid ("std_dev", "must not be negative");
         return;
      end if;
      Compute (Value.Value, From, To, Result.Value, Ratio, Status);
      if Status.Kind /= Ok then
         Result := (Value => 0.0, Std_Dev => 0.0);
         return;
      end if;
      Result.Std_Dev := abs Value.Std_Dev * abs Ratio;
      if not Ops.Is_Finite (Result.Std_Dev) then
         Result := (Value => 0.0, Std_Dev => 0.0);
         Status := Invalid ("std_dev", "the converted value is too large");
      end if;
   exception
      when Constraint_Error =>
         Result := (Value => 0.0, Std_Dev => 0.0);
         Status := Invalid ("std_dev", "the converted value is too large");
   end Convert;
end Ricemath_Units_Glue.Convert;
