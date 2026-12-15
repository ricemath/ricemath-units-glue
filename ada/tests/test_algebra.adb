with Ada.Strings.Fixed, Ada.Strings.Unbounded, Ada.Text_IO;
use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay; use Fixture_Reader;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Float_Ops;
package body Test_Algebra is
   generic
      type Real is digits <>;
   package Checks is
      procedure Fixtures;
      procedure Properties;
   end Checks;
   package body Checks is
      package A is new Ricemath_Units_Glue.Algebra (Real);
      package Ops is new Ricemath_Units_Glue.Float_Ops (Real);
      use A;
      Dir : constant String := "tests/fixtures/";
      type Rows is array (1 .. 708) of Unbounded_String;
      Definitions : constant Rows :=
        [for I in Rows'Range => To_Unbounded_String (Row (Dir & "exact.tsv", I))];
      function Part (S : String; N : Positive; Sep : Character) return String is
        (Field (String'[for C of S => (if C = Sep then Character'Val (9) else C)], N));
      function Rat (S : String) return Rational is
        (Int128'Value (Part (S, 1, '/')), Int128'Value (Part (S, 2, '/')));
      function Decode (S : String) return Unit is
        (Dims => [for I in 1 .. Base_Count =>
           Integer'Value (Part (Part (S, 1, ';'), I, ','))],
         Factor => Rat (Part (S, 2, ';')), Pi => Integer'Value (Part (S, 3, ';')),
         Offset => Rat (Part (S, 4, ';')));
      --  Resolve definitions from generated rows, without copying table values.
      function Find (Name, Args : String) return String is
      begin
         for Data of Definitions loop
            declare
               R : constant String := To_String (Data);
            begin
               if Field (R, 1) = Name and then Field (R, 2) = Args
                 and then Field (R, 3) = "-" then return Field (R, 4); end if;
            end;
         end loop;
         Assert (False, "missing fixture " & Name & " " & Args); return "";
      end Find;
      function Lookup (Symbol : String) return Unit is (Decode (Find ("find_unit", Symbol)));
      function Unit_Of (S : String) return Unit is
         U : Unit := One;
         E : Error;
         I : Positive := 1;
      begin
         if S = "1" then return U; end if;
         if Ada.Strings.Fixed.Index (S, " ") = 0
           and then Ada.Strings.Fixed.Index (S, "|") = 0
           and then Ada.Strings.Fixed.Index (S, "^") = 0
         then
            return Lookup (S);
         end if;
         while Part (S, I, ' ') /= "" loop
            declare
               Item : constant String := Part (S, I, ' ');
               Base : constant String := Part (Item, 1, '^');
               Exp : constant String := Part (Item, 2, '^');
               V, W, Base_Unit : Unit := One;
               P : Rational := (1, 1);
            begin
               if Ada.Strings.Fixed.Index (Base, "|") /= 0 then
                  declare
                     K : constant Integer := Integer'Value
                       (Part (Find ("find_prefix", Part (Base, 1, '|')), 3, '|'));
                  begin
                     if K >= 0 then P.Num := 10 ** K; else P.Den := 10 ** (-K); end if;
                  end;
                  V := Lookup (Part (Base, 2, '|'));
                  W.Factor := P;
                  Base_Unit := V;
                  Product (W, Base_Unit, V, E);
                  Assert (E.Kind = Ok, "prefix " & S);
               else
                  V := Lookup (Base);
               end if;
               Power_Unit (V, (if Exp = "" then 1 else Integer'Value (Exp)), W, E);
               Assert (E.Kind = Ok, "decode power " & S);
               Product (U, W, V, E);
               Assert (E.Kind = Ok, "decode product " & S);
               U := V;
            end;
            I := I + 1;
         end loop;
         return U;
      end Unit_Of;
      function Code (E : Error) return String is
        (case E.Kind is
           when Ok => "-",
           when Invalid_Input => "InvalidInput:" & Image (E.Name),
           when No_Value => "NoValue",
           when Dimension_Mismatch => "DimensionMismatch",
           when others => "unexpected error");
      procedure Exact_Row (R : String; Count : in out Natural) is
         Name : constant String := Field (R, 1);
         Args : constant String := Field (R, 2);
         U, V, W : Unit := One;
         C : Conversion_Map;
         E : Error;

      begin
         if Name not in "product" | "quotient" | "power" | "root" | "conversion" then
            return;
         end if;
         Count := Count + 1;
         U := Unit_Of (Part (Args, 1, ','));
         if Name in "power" | "root" then
            if Name = "power" then Power_Unit (U, Integer'Value (Part (Args, 2, ',')), W, E);
            else Root (U, Integer'Value (Part (Args, 2, ',')), W, E); end if;
         else
            V := Unit_Of (Part (Args, 2, ','));
            if Name = "product" then Product (U, V, W, E);
            elsif Name = "quotient" then Quotient (U, V, W, E);
            else Conversion (U, V, C, E); end if;
         end if;
         Assert (Code (E) = Field (R, 3), R & " got " & Message (E));
         if E.Kind = Ok then
            if Name = "conversion" then
               Assert (C = Conversion_Map'(Rat (Part (Field (R, 4), 1, ';')),
                 Integer'Value (Part (Field (R, 4), 2, ';')),
                 Rat (Part (Field (R, 4), 3, ';'))), R);
            else
               Assert (W = Decode (Field (R, 4)), R);
               if Field (R, 5) /= "-" then
                  declare
                     Y : Real;
                     X : constant Long_Float := To_Number (Field (R, 5));
                  begin
                     Factor_Value (W, Y, E);
                     Assert (E.Kind = Ok and then abs (Long_Float (Y) - X)
                       <= 8.0 * Long_Float (Ops.Epsilon) * abs X, "route X " & R);
                  end;
               end if;
            end if;
         end if;
      end Exact_Row;
      --  Given all algebra rows, when replayed, then exact text, errors and bounds match.
      procedure Fixtures is
         F : Ada.Text_IO.File_Type;
         Count, Factors, Errors : Natural := 0;
         Path : constant String := Dir &
           (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv");
      begin
         for Data of Definitions loop
            Exact_Row (To_String (Data), Count);
         end loop;
         Assert (Count = 110, "all exact algebra rows");
         Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (F) loop
            declare
               R : constant String := Ada.Text_IO.Get_Line (F);
               Y : Real;
               E : Error;
            begin
               if Field (R, 1) = "factor_value" then
                  Factors := Factors + 1;
                  Factor_Value (Unit_Of (Field (R, 3)), Y, E);
                  Assert (Code (E) = Field (R, 4), R & " error");
                  if E.Kind = Ok then
                     Assert (Replay.Row_Ok (R, Long_Float (Y), Long_Float (Ops.Epsilon),
                       Long_Float (Ops.Tiny)), R & " float value");
                  else Errors := Errors + 1; end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (F);
         Assert (Factors = 98 and Errors = (if Real'Machine_Mantissa = 24 then 1 else 0),
           "factor row coverage");
      end Fixtures;
      --  Given reverse conversion maps, when composed, then ratio and zero are identities.
      procedure Conversion_Properties is
         Pairs : constant String := "degF,degC K,degF psi,atm deg,rad";
         C, D : Conversion_Map;
         U, V, R : Unit;
         E : Error;
      begin
         for I in 1 .. 4 loop
            U := Unit_Of (Part (Part (Pairs, I, ' '), 1, ','));
            V := Unit_Of (Part (Part (Pairs, I, ' '), 2, ','));
            Conversion (U, V, C, E); Assert (E.Kind = Ok, "forward map");
            Conversion (V, U, D, E); Assert (E.Kind = Ok, "reverse map");
            U := One; V := One;
            U.Factor := C.Ratio; V.Factor := D.Ratio;
            Product (U, V, R, E);
            Assert (E.Kind = Ok and R = One and C.Pi = -D.Pi, "map inverse");
            if C.Pi = 0 then
               Assert ((-C.Zero.Num) * C.Ratio.Num * D.Zero.Den =
                 D.Zero.Num * C.Zero.Den * C.Ratio.Den, "reverse zero point");
            end if;
         end loop;
      end Conversion_Properties;
      --  Given boundary inputs, when checked, then first errors and rounding are preserved.
      procedure Edges is
         U, V, W : Unit := One;
         C : Conversion_Map;
         E : Error;
         Y : Real;
      begin
         U.Offset := (1, 1); V.Offset := (1, 1);
         Product (U, V, W, E);
         Assert (E = Invalid ("a", "an affine unit (degC, degF) cannot enter a product, "
           & "quotient, power or root"), "affine a first");
         Quotient (One, V, W, E);
         Assert (E.Kind = Invalid_Input and then Image (E.Name) = "b", "affine b");
         Power_Unit (U, 0, W, E);
         Assert (E.Kind = Invalid_Input and then Image (E.Name) = "u", "affine zero power");
         Root (U, 0, W, E);
         Assert (E.Kind = Invalid_Input and then Image (E.Name) = "u", "affine before n");
         Root (One, 0, W, E);
         Assert (E = Invalid ("n", "must be 1 or greater"), "root n text");
         U := One; U.Factor := (999_999, 1);
         Root (U, 3, W, E);
         Assert (E = Invalid ("u", "the root of the unit is not exact"), "inexact root");
         U.Factor := (1_000_000, 1); Root (U, 3, W, E);
         Assert (E.Kind = Ok and W.Factor = Rational'(100, 1), "exact cube root");
         U.Factor := (10 ** 38, 1); Root (U, 2, W, E);
         Assert (E.Kind = Ok and W.Factor = Rational'(10 ** 19, 1), "large square root");
         Root (U, 19, W, E);
         Assert (E.Kind = Ok and W.Factor = Rational'(100, 1), "large root degree");
         U.Factor := (Int128'Last, 1); Root (U, 1, W, E);
         Assert (E.Kind = Ok and W = U, "identity root");
         Root (U, 2, W, E); Assert (E.Kind = Invalid_Input, "inexact maximum root");
         Root (One, Integer'Last, W, E); Assert (E.Kind = Ok and W = One, "large n");
         Power_Unit (One, Integer'First, W, E);
         Assert (E.Kind = Ok and W = One, "minimum exponent");
         U := One; U.Dims := Ricemath_Units_Glue.Length; U.Factor := (Int128'Last, 1);
         V := One; V.Dims := Time; V.Factor := (1, Int128'Last);
         Conversion (U, V, C, E);
         Assert (E = Error'(Dimension_Mismatch, Ricemath_Units_Glue.Length, Time), "dimensions before ratio");
         U := One; U.Pi := 5; Factor_Value (U, Y, E);
         Assert (E = Error'(No_Value,
           To_Text ("the power of pi of the unit is larger than 4")), "pi limit text");
         U := One; U.Factor := (2 ** Real'Machine_Mantissa + 1, 1);
         Factor_Value (U, Y, E);
         Assert (E.Kind = Ok and Y = 2.0 ** Real'Machine_Mantissa, "tie to even down");
         U.Factor.Num := U.Factor.Num + 2; Factor_Value (U, Y, E);
         Assert (E.Kind = Ok and Y = 2.0 ** Real'Machine_Mantissa + 4.0, "tie to even up");
      end Edges;
      --  Given linear units, when combined and reversed, then algebra identities hold.
      procedure Properties is
         Specs : constant String := "lbf in BTU_IT h k|m deg gal psi u|s mol";
         U, V, P, Q, W, Inv : Unit;
         E : Error;
      begin
         for I in 1 .. 10 loop
            U := Unit_Of (Part (Specs, I, ' '));
            for J in 1 .. 10 loop
               V := Unit_Of (Part (Specs, J, ' '));
               Product (U, V, P, E); Assert (E.Kind = Ok, "product");
               Product (V, U, Q, E); Assert (E.Kind = Ok and P = Q, "commutes");
               for K in U.Dims'Range loop
                  Assert (P.Dims (K) = U.Dims (K) + V.Dims (K), "dimensions add");
               end loop;
               Quotient (U, V, Q, E); Assert (E.Kind = Ok, "quotient");
               Power_Unit (V, -1, Inv, E); Assert (E.Kind = Ok, "inverse");
               Product (U, Inv, W, E); Assert (E.Kind = Ok and W = Q, "divide");
            end loop;
            for N in 1 .. 3 loop
               Power_Unit (U, N, P, E);
               if E.Kind = Ok then
                  Root (P, N, Q, E); Assert (E.Kind = Ok and Q = U, "root undoes power");
               end if;
            end loop;
            Power_Unit (U, 0, P, E); Assert (E.Kind = Ok and P = One, "zero power");
         end loop;
         Conversion_Properties;
         Edges;
      end Properties;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      F32.Fixtures; F64.Fixtures;
   end Test_Replay;
   procedure Test_Properties (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      F32.Properties; F64.Properties;
   end Test_Properties;
end Test_Algebra;
