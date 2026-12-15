with Ricemath_Units_Glue.Float_Ops;

package body Ricemath_Units_Glue.Algebra is
   type UInt128 is mod 2**128;
   Affine_Reason : constant String :=
     "an affine unit (degC, degF) cannot enter a product, quotient, power or root";
   function Gcd (A, B : Int128) return Int128 is
      X : Int128 := abs A;
      Y : Int128 := abs B;
      R : Int128;
   begin
      while Y /= 0 loop
         R := X rem Y;
         X := Y;
         Y := R;
      end loop;
      return X;
   end Gcd;
   procedure Multiply (A, B : Rational; V : out Rational; E : out Error) is
      G1 : constant Int128 := Gcd (A.Num, B.Den);
      G2 : constant Int128 := Gcd (B.Num, A.Den);
   begin
      V := ((A.Num / G1) * (B.Num / G2), (A.Den / G2) * (B.Den / G1));
      E := (Kind => Ok);
   exception
      when Constraint_Error =>
         V := (0, 1);
         E := Too_Large;
   end Multiply;
   procedure Divide (A, B : Rational; V : out Rational; E : out Error) is
      Inv : Rational;
   begin
      V := (0, 1);
      if B.Num = 0 then
         E := Invalid ("divisor", "must not be 0");
         return;
      end if;
      Inv := ((if B.Num < 0 then -B.Den else B.Den), abs B.Num);
      Multiply (A, Inv, V, E);
   end Divide;
   procedure Subtract (A, B : Rational; V : out Rational; E : out Error) is
      G           : constant Int128 := Gcd (A.Den, B.Den);
      Num, Den, H : Int128;
   begin
      Num := A.Num * (B.Den / G) - B.Num * (A.Den / G);
      Den := (A.Den / G) * B.Den;
      H := Gcd (Num, Den);
      V := (Num / H, Den / H);
      E := (Kind => Ok);
   exception
      when Constraint_Error =>
         V := (0, 1);
         E := Too_Large;
   end Subtract;
   procedure Rat_Power
     (R : Rational; K : Integer; V : out Rational; E : out Error)
   is
      B    : Rational := R;
      P    : Rational := (1, 1);
      Temp : Rational;
      N    : Long_Long_Integer := abs Long_Long_Integer (K);
   begin
      V := P;
      E := (Kind => Ok);
      if K < 0 then
         Divide (P, R, B, E);
         if E.Kind /= Ok then
            return;
         end if;
      end if;
      while N /= 0 loop
         if N rem 2 = 1 then
            Multiply (P, B, Temp, E);
            if E.Kind /= Ok then
               return;
            end if;
            P := Temp;
         end if;
         N := N / 2;
         if N /= 0 then
            Multiply (B, B, Temp, E);
            if E.Kind /= Ok then
               return;
            end if;
            B := Temp;
         end if;
      end loop;
      V := P;
   end Rat_Power;
   --  Long division emits mantissa bits and retains the exact remainder for ties.
   generic
      type F is digits <>;
   procedure Evaluate (U : Unit; V : out F; E : out Error);
   procedure Evaluate (U : Unit; V : out F; E : out Error) is
      package F_Ops is new Ricemath_Units_Glue.Float_Ops (F);
      A   : UInt128 := UInt128 (abs U.Factor.Num);
      B   : UInt128 := UInt128 (U.Factor.Den);
      M   : UInt128;
      Exp : Integer := 0;
      Pi  : F;
   begin
      V := 0.0;
      E := (Kind => Ok);
      if U.Pi not in -Max_Unit_Pi .. Max_Unit_Pi then
         E :=
           (No_Value,
            To_Text ("the power of pi of the unit is larger than 4"));
         return;
      end if;
      if A = 0 then
         return;
      end if;
      while A < B loop
         A := A * 2;
         Exp := Exp - 1;
      end loop;
      while A / B >= 2 loop
         B := B * 2;
         Exp := Exp + 1;
      end loop;
      if Exp < F'Machine_Emin - 1 then
         E := Not_Finite;
         return;
      end if;
      M := 1;
      A := A - B;
      for I in 1 .. F'Machine_Mantissa - 1 loop
         M := M * 2;
         --  A*2 can exceed 128 bits when B was scaled; compare by subtraction.
         if A >= B - A then
            A := A - (B - A);
            M := M + 1;
         else
            A := A * 2;
         end if;
      end loop;
      if A > B - A or else (A = B - A and then M rem 2 = 1) then
         M := M + 1;
      end if;
      V := F'Scaling (F (M), Exp - F'Machine_Mantissa + 1);
      if U.Factor.Num < 0 then
         V := -V;
      end if;
      if U.Pi /= 0 then
         if not F_Ops.Pi_Power (U.Pi, Pi) then
            E := Not_Finite;
            return;
         end if;
         V := V * Pi;
      end if;
      if not F_Ops.Is_Finite (V) or else abs V < F_Ops.Tiny then
         E := Not_Finite;
      end if;
   exception
      when Constraint_Error =>
         V := 0.0;
         E := Not_Finite;
   end Evaluate;
   procedure Eval_Real is new Evaluate (Real);
   procedure Eval_Wide is new Evaluate (Long_Float);
   procedure Factor_Value (U : Unit; Value : out Real; Status : out Error) is
   begin
      Eval_Real (U, Value, Status);
   end Factor_Value;
   procedure Finish (V : Unit; Value : out Unit; Status : out Error) is
      Scale : Long_Float;
   begin
      Value := One;
      if V.Factor.Num <= 0 then
         Status := Invalid ("factor", "must be greater than 0");
         return;
      end if;
      Eval_Wide (V, Scale, Status);
      if Status.Kind = Ok then
         Value := V;
      end if;
   end Finish;
   procedure Binary_Unit
     (A, B : Unit; Dividing : Boolean; Value : out Unit; Status : out Error)
   is
      V : Unit := One;
   begin
      Value := One;
      if A.Offset.Num /= 0 then
         Status := Invalid ("a", Affine_Reason);
         return;
      end if;
      if B.Offset.Num /= 0 then
         Status := Invalid ("b", Affine_Reason);
         return;
      end if;
      for I in V.Dims'Range loop
         V.Dims (I) :=
           (if Dividing
            then A.Dims (I) - B.Dims (I)
            else A.Dims (I) + B.Dims (I));
      end loop;
      if Dividing then
         Divide (A.Factor, B.Factor, V.Factor, Status);
      else
         Multiply (A.Factor, B.Factor, V.Factor, Status);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      V.Pi := (if Dividing then A.Pi - B.Pi else A.Pi + B.Pi);
      Finish (V, Value, Status);
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Binary_Unit;
   procedure Product (A, B : Unit; Value : out Unit; Status : out Error) is
   begin
      Binary_Unit (A, B, False, Value, Status);
   end Product;
   procedure Quotient (A, B : Unit; Value : out Unit; Status : out Error) is
   begin
      Binary_Unit (A, B, True, Value, Status);
   end Quotient;
   procedure Power_Unit
     (U : Unit; K : Integer; Value : out Unit; Status : out Error)
   is
      V : Unit := One;
   begin
      Value := One;
      if U.Offset.Num /= 0 then
         Status := Invalid ("u", Affine_Reason);
         return;
      end if;
      for I in V.Dims'Range loop
         V.Dims (I) := U.Dims (I) * K;
      end loop;
      Rat_Power (U.Factor, K, V.Factor, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      V.Pi := U.Pi * K;
      Finish (V, Value, Status);
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Power_Unit;
   --  Compare mid**n with x without overflowing; square and multiply is bounded.
   function Compare_Power
     (Mid : UInt128; N : Positive; X : UInt128) return Integer
   is
      P : UInt128 := 1;
      B : UInt128 := Mid;
      K : Natural := N;
   begin
      while K /= 0 loop
         if K rem 2 = 1 then
            if B /= 0 and then P > X / B then
               return 1;
            end if;
            P := P * B;
         end if;
         K := K / 2;
         if K /= 0 then
            if B /= 0 and then B > X / B then
               return 1;
            end if;
            B := B * B;
         end if;
      end loop;
      return (if P < X then -1 elsif P = X then 0 else 1);
   end Compare_Power;
   function Exact_Root (X : Int128; N : Positive) return Int128 is
      Lo  : UInt128 := 0;
      Hi  : UInt128 := UInt128 (X);
      Mid : UInt128;
   begin
      if N = 1 then
         return X;
      end if;
      while Lo < Hi loop
         Mid := Lo + (Hi - Lo) / 2;
         if Compare_Power (Mid, N, UInt128 (X)) < 0 then
            Lo := Mid + 1;
         else
            Hi := Mid;
         end if;
      end loop;
      return
        (if Compare_Power (Lo, N, UInt128 (X)) = 0 then Int128 (Lo) else -1);
   end Exact_Root;
   procedure Root (U : Unit; N : Integer; Value : out Unit; Status : out Error)
   is
      V        : Unit := One;
      Num, Den : Int128;
   begin
      Value := One;
      if U.Offset.Num /= 0 then
         Status := Invalid ("u", Affine_Reason);
         return;
      end if;
      if N < 1 then
         Status := Invalid ("n", "must be 1 or greater");
         return;
      end if;
      Status := Invalid ("u", "the root of the unit is not exact");
      for I in V.Dims'Range loop
         if U.Dims (I) rem N /= 0 then
            return;
         end if;
         V.Dims (I) := U.Dims (I) / N;
      end loop;
      if U.Pi rem N /= 0 then
         return;
      end if;
      Num := Exact_Root (abs U.Factor.Num, N);
      if Num < 0 then
         return;
      end if;
      Den := Exact_Root (U.Factor.Den, N);
      if Den < 0 then
         return;
      end if;
      V.Factor := (Num, Den);
      V.Pi := U.Pi / N;
      Finish (V, Value, Status);
   end Root;
   procedure Conversion
     (From, To : Unit; Value : out Conversion_Map; Status : out Error)
   is
      V       : Conversion_Map;
      Z, Temp : Rational;
   begin
      Value := V;
      if From.Dims /= To.Dims then
         Status := (Dimension_Mismatch, From.Dims, To.Dims);
         return;
      end if;
      Divide (From.Factor, To.Factor, V.Ratio, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      V.Pi := From.Pi - To.Pi;
      if V.Pi /= 0 and then (From.Offset.Num /= 0 or else To.Offset.Num /= 0)
      then
         Status :=
           (No_Value,
            To_Text ("the zero point of the conversion is not rational"));
         return;
      end if;
      Multiply (To.Offset, To.Factor, Z, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Divide (Z, From.Factor, Temp, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Subtract (Temp, From.Offset, V.Zero, Status);
      if Status.Kind = Ok then
         Value := V;
      end if;
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Conversion;
end Ricemath_Units_Glue.Algebra;
