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
   function Multiply (A, B : Rational) return Rational is
      G1 : constant Int128 := Gcd (A.Num, B.Den);
      G2 : constant Int128 := Gcd (B.Num, A.Den);
   begin
      return ((A.Num / G1) * (B.Num / G2), (A.Den / G2) * (B.Den / G1));
   end Multiply;
   function Divide (A, B : Rational) return Rational
   is (Multiply (A, ((if B.Num < 0 then -B.Den else B.Den), abs B.Num)));
   function Subtract (A, B : Rational) return Rational is
      G   : constant Int128 := Gcd (A.Den, B.Den);
      Num : constant Int128 := A.Num * (B.Den / G) - B.Num * (A.Den / G);
      Den : constant Int128 := (A.Den / G) * B.Den;
      H   : constant Int128 := Gcd (Num, Den);
   begin
      return (Num / H, Den / H);
   end Subtract;
   function Rat_Power (R : Rational; K : Integer) return Rational
   is (if K = Integer'First and then R = Rational'(1, 1)
       then R
       elsif K < 0
       then Rational'(R.Den**(-K), R.Num**(-K))
       else Rational'(R.Num**K, R.Den**K));
   --  Unit factors are positive. Long division retains the remainder for ties.
   procedure Factor_Value (U : Unit; Value : out Real; Status : out Error) is
      package F_Ops is new Ricemath_Units_Glue.Float_Ops (Real);
      A   : UInt128 := UInt128 (abs U.Factor.Num);
      B   : UInt128 := UInt128 (U.Factor.Den);
      M   : UInt128;
      Exp : Integer := 0;
      Pi  : Real;
   begin
      Value := 0.0;
      Status := (Kind => Ok);
      if U.Pi not in -Max_Unit_Pi .. Max_Unit_Pi then
         Status :=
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
      if Exp < Real'Machine_Emin - 1 then
         Status := Not_Finite;
         return;
      end if;
      M := 1;
      A := A - B;
      for I in 1 .. Real'Machine_Mantissa - 1 loop
         --  Compare by subtraction because twice the remainder can exceed 128 bits.
         M := M * 2 + Boolean'Pos (A >= B - A);
         A := (if A >= B - A then A - (B - A) else A * 2);
      end loop;
      if A > B - A or else (A = B - A and then M rem 2 = 1) then
         M := M + 1;
      end if;
      Value := Real'Scaling (Real (M), Exp - Real'Machine_Mantissa + 1);
      if U.Factor.Num < 0 then
         Value := -Value;
      end if;
      if F_Ops.Pi_Power (U.Pi, Pi) then
         Value := Value * Pi;
      end if;
      if not F_Ops.Is_Finite (Value) or else abs Value < F_Ops.Tiny then
         Status := Not_Finite;
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Status := Not_Finite;
   end Factor_Value;
   procedure Finish (V : Unit; Value : out Unit; Status : out Error) is
   begin
      --  A positive i128 ratio times pi**k is always normal and finite in f64.
      Status :=
        (if V.Factor.Num <= 0
         then Invalid ("factor", "must be greater than 0")
         elsif V.Pi not in -Max_Unit_Pi .. Max_Unit_Pi
         then
           Error'
             (No_Value,
              To_Text ("the power of pi of the unit is larger than 4"))
         else Error'(Kind => Ok));
      Value := (if Status.Kind = Ok then V else One);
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
      V.Factor :=
        (if Dividing
         then Divide (A.Factor, B.Factor)
         else Multiply (A.Factor, B.Factor));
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
      V.Factor := Rat_Power (U.Factor, K);
      V.Pi := U.Pi * K;
      Finish (V, Value, Status);
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Power_Unit;
   --  Checked exponentiation bounds the comparison without modular wraparound.
   function Compare_Power
     (Mid : UInt128; N : Positive; X : UInt128) return Integer
   is
      P : Int128;
   begin
      P := Int128 (Mid)**N;
      return (if UInt128 (P) < X then -1 elsif UInt128 (P) = X then 0 else 1);
   exception
      when Constraint_Error =>
         return 1;
   end Compare_Power;
   function Exact_Root (X : Int128; N : Positive) return Int128 is
      Lo  : UInt128 := 0;
      Hi  : UInt128 := UInt128 (X);
      Mid : UInt128;
   begin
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
      if (for some D of U.Dims => D rem N /= 0) or else U.Pi rem N /= 0 then
         return;
      end if;
      V.Dims := [for D of U.Dims => D / N];
      Num := Exact_Root (abs U.Factor.Num, N);
      Den := Exact_Root (U.Factor.Den, N);
      if Num < 0 or else Den < 0 then
         return;
      end if;
      V.Factor := (Num, Den);
      V.Pi := U.Pi / N;
      Finish (V, Value, Status);
   end Root;
   procedure Conversion
     (From, To : Unit; Value : out Conversion_Map; Status : out Error)
   is
      V : Conversion_Map;
   begin
      Value := V;
      if From.Dims /= To.Dims then
         Status := (Dimension_Mismatch, From.Dims, To.Dims);
         return;
      end if;
      V.Ratio := Divide (From.Factor, To.Factor);
      V.Pi := From.Pi - To.Pi;
      if V.Pi /= 0 and then (From.Offset.Num /= 0 or else To.Offset.Num /= 0)
      then
         Status :=
           (No_Value,
            To_Text ("the zero point of the conversion is not rational"));
         return;
      end if;
      V.Zero :=
        Subtract
          (Divide (Multiply (To.Offset, To.Factor), From.Factor), From.Offset);
      Value := V;
      Status := (Kind => Ok);
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Conversion;
   procedure Exact_Conversion
     (Value    : Rational;
      From, To : Unit;
      Result   : out Rational;
      Status   : out Error)
   is
      C : Conversion_Map;
   begin
      Result := (0, 1);
      Conversion (From, To, C, Status);
      if Status.Kind = Ok then
         if C.Pi /= 0 then
            Status :=
              (No_Value,
               To_Text ("the conversion contains a nonzero power of pi"));
         else
            Result := Multiply (Subtract (Value, C.Zero), C.Ratio);
         end if;
      end if;
   exception
      when Constraint_Error =>
         Status := Too_Large;
   end Exact_Conversion;
end Ricemath_Units_Glue.Algebra;
