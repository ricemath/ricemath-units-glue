with Ada.Strings.Fixed, Ada.Strings.Unbounded, Ada.Text_IO, Ada.Unchecked_Conversion;
with Interfaces;
use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay; use Fixture_Reader;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Float_Ops;
with Ricemath_Units_Glue.Convert, Ricemath_Units_Glue.Format, Ricemath_Units_Glue.Lookup;
package body Test_Algebra is type Rows is array (1 .. 708) of Unbounded_String;
   Definitions : constant Rows := [for I in Rows'Range => To_Unbounded_String (Row ("tests/fixtures/exact.tsv", I))];
   function Part (S : String; N : Positive; Sep : Character) return String is (Field (String'[for C of S => (if C = Sep then Character'Val (9) else C)], N));
   function Find (Name, Args : String) return String is begin for Data of Definitions loop declare R : constant String := To_String (Data); begin
            if Field (R, 1) = Name and then Field (R, 2) = Args and then Field (R, 3) = "-" then return Field (R, 4); end if; end; end loop;
      Assert (False, "missing fixture " & Name & " " & Args); return "";
   end Find;
   function Single (S : String) return Float is
      function Cast is new Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   begin
      return (if S = "NaN" then Cast (16#7fc0_0000#) elsif S = "inf" then Cast (16#7f80_0000#)
              elsif S = "-inf" then Cast (16#ff80_0000#) else Float'Value (S));
   end Single;
   generic
      type Real is digits <>;
      with function Number (S : String) return Real;
   package Checks is
      procedure Run (Fixtures : Boolean);
   end Checks;
   package body Checks is
      package A is new Ricemath_Units_Glue.Algebra (Real); use A;
      package Cvt is new Ricemath_Units_Glue.Convert (A);
      package Fmt is new Ricemath_Units_Glue.Format (A);
      package L is new Ricemath_Units_Glue.Lookup (A); use type L.Prefix;
      package Ops is new Ricemath_Units_Glue.Float_Ops (Real);
      function Rat (S : String) return Rational is (Int128'Value (Part (S, 1, '/')), Int128'Value (Part (S, 2, '/')));
      function Decode (S : String) return Unit is ([for I in 1 .. Base_Count => Integer'Value (Part (Part (S, 1, ';'), I, ','))],
         Rat (Part (S, 2, ';')), Integer'Value (Part (S, 3, ';')), Rat (Part (S, 4, ';')));
      function Unit_Of (S : String) return Unit is U, V, W, B : Unit := One; E : Error; I : Positive := 1; begin if S = "1" then return U; end if;
         if Ada.Strings.Fixed.Index (S, " ") = 0 and then Ada.Strings.Fixed.Index (S, "|") = 0
           and then Ada.Strings.Fixed.Index (S, "^") = 0 then return Decode (Find ("find_unit", S)); end if; while Part (S, I, ' ') /= "" loop declare
               Item : constant String := Part (S, I, ' '); Base : constant String := Part (Item, 1, '^');
               Exponent : constant String := Part (Item, 2, '^'); Prefix : constant String := Part (Base, 2, '|'); begin
               V := Decode (Find ("find_unit", (if Prefix = "" then Base else Prefix))); if Prefix /= "" then
                  declare K : constant Integer := Integer'Value (Part (Find ("find_prefix", Part (Base, 1, '|')), 3, '|')); begin
                     B := One; B.Factor := (if K >= 0 then Rational'(10 ** K, 1) else Rational'(1, 10 ** (-K))); W := V; Product (B, W, V, E); Assert (E.Kind = Ok, "prefix " & S); end;
               end if; Power_Unit (V, (if Exponent = "" then 1 else Integer'Value (Exponent)), W, E); Assert (E.Kind = Ok, "power " & S);
               Product (U, W, V, E); Assert (E.Kind = Ok, "product " & S); U := V; I := I + 1; end; end loop; return U;
      end Unit_Of;
      function Code (E : Error) return String is (case E.Kind is when Ok => "-", when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when No_Value => "NoValue", when Dimension_Mismatch => "DimensionMismatch", when Unknown_Unit => "UnknownUnit@" & Ada.Strings.Fixed.Trim (E.Position'Image, Ada.Strings.Both), when Prefix_Not_Allowed => "PrefixNotAllowed@" & Ada.Strings.Fixed.Trim (E.Position'Image, Ada.Strings.Both), when others => "unexpected");
      U, V, W, P, Q, Inv : Unit := One; C, D : Conversion_Map; E : Error; Y : Real; Count, Factors, Errors, Converts, Convert_Errors, Xs : Natural := 0; F : Ada.Text_IO.File_Type;
      Extra_Counts : Dimension := [others => 0];
      procedure Extra_Row (R : String) is
         Name : constant String := Field (R, 1); Args : constant String := Field (R, 2); Want : constant String := Field (R, 4);
         Buf : String (1 .. Max_Text) := [others => '?']; N : Natural; Txt : Text; Prefix : L.Prefix; Value : Rational; Index : Positive;
      begin
         if Name = "find_unit" then Index := 1; L.Find_Unit (Args, W, E);
         elsif Name = "find_prefix" then Index := 2; L.Find_Prefix (Args, Prefix, E);
         elsif Name = "symbol_of" then Index := 3; Fmt.Symbol_Of (Unit_Of (Args), Txt, E);
         elsif Name = "format_base" then Index := 4; Fmt.Format_Base
           ([for I in 1 .. Base_Count => Integer'Value (Part (Args, I, ','))], Buf (1 .. Natural'Value (Part (Args, 8, ','))), N, E);
         elsif Name = "convert_exact" then Index := 5;
            Cvt.Convert_Exact (Rat (Part (Args, 1, ',')), Unit_Of (Part (Args, 2, ',')), Unit_Of (Part (Args, 3, ',')), Value, E);
         else return; end if;
         Extra_Counts (Index) := Extra_Counts (Index) + 1; Assert (Code (E) = Field (R, 3), R & Message (E));
         if E.Kind = Ok then
            case Index is
               when 1 => Assert (W = Decode (Want), R);
                  if Field (R, 5) /= "-" then Factor_Value (W, Y, E); Assert (E.Kind = Ok and then
                    abs (Long_Float (Y) - To_Number (Field (R, 5))) <= 8.0 * Long_Float (Ops.Epsilon) * abs To_Number (Field (R, 5)), "X " & R); end if;
               when 2 => Assert (Image (Prefix.Symbol) & "|" & Image (Prefix.Name) & "|" & Ada.Strings.Fixed.Trim (Prefix.Exponent'Image, Ada.Strings.Both) = Want, R);
               when 3 => Assert (Image (Txt) = Want, R);
               when 4 => Assert (Buf (1 .. N) = Want, R);
               when others => Assert (Value = Rat (Want), R);
            end case;
         elsif Index = 4 then Assert ((for all Ch of Buf => Ch = '?'), "atomic"); end if;
      end Extra_Row;
      procedure Replay_Fixtures is begin
         --  Given generated rows, when replayed in each precision, then exact results and O/X bounds match.
         for Data of Definitions loop declare R : constant String := To_String (Data); Name : constant String := Field (R, 1); Args : constant String := Field (R, 2); begin
               Extra_Row (R);
               if Name in "product" | "quotient" | "power" | "root" | "conversion" then Count := Count + 1; U := Unit_Of (Part (Args, 1, ','));
                  if Name = "power" then Power_Unit (U, Integer'Value (Part (Args, 2, ',')), W, E); elsif Name = "root" then Root (U, Integer'Value (Part (Args, 2, ',')), W, E); else
                     V := Unit_Of (Part (Args, 2, ',')); if Name = "product" then Product (U, V, W, E);
                     elsif Name = "quotient" then Quotient (U, V, W, E); else Conversion (U, V, C, E); end if; end if; Assert (Code (E) = Field (R, 3), R & Message (E)); if E.Kind = Ok then
                     if Name = "conversion" then Assert (C = Conversion_Map'(Rat (Part (Field (R, 4), 1, ';')),
                          Integer'Value (Part (Field (R, 4), 2, ';')), Rat (Part (Field (R, 4), 3, ';'))), R); else Assert (W = Decode (Field (R, 4)), R); if Field (R, 5) /= "-" then
                           Factor_Value (W, Y, E); Assert (E.Kind = Ok and then abs (Long_Float (Y) - To_Number (Field (R, 5)))
                             <= 8.0 * Long_Float (Ops.Epsilon) * abs To_Number (Field (R, 5)), "route X " & R); end if; end if; end if; end if; end; end loop;
         Assert (Extra_Counts = Dimension'[156, 31, 68, 60, 16, 0, 0], "extra coverage");
         Assert (Count = 110, "exact coverage"); Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "tests/fixtures/" & (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv"));
         while not Ada.Text_IO.End_Of_File (F) loop declare R : constant String := Ada.Text_IO.Get_Line (F); begin if Field (R, 1) in "factor_value" | "convert" then
                  if Field (R, 1) = "factor_value" then Factors := Factors + 1; Factor_Value (Unit_Of (Field (R, 3)), Y, E);
                  else Converts := Converts + 1; Cvt.Convert (Number (Field (R, 2)), Unit_Of (Part (Field (R, 3), 1, ',')), Unit_Of (Part (Field (R, 3), 2, ',')), Y, E); end if; Assert (Code (E) = Field (R, 4), R);
                  if E.Kind = Ok then Assert (Replay.Row_Ok (R, Long_Float (Y), Long_Float (Ops.Epsilon), Long_Float (Ops.Tiny)), R); if Field (R, 1) = "convert" and Field (R, 8) /= "-" then Xs := Xs + 1; end if;
                  elsif Field (R, 1) = "convert" then Convert_Errors := Convert_Errors + 1; else Errors := Errors + 1; end if; end if; end;
         end loop; Ada.Text_IO.Close (F); Assert (Factors = 98 and Errors = (if Real'Machine_Mantissa = 24 then 1 else 0), "factor coverage");
         Assert (Converts = 452 and Convert_Errors = (if Real'Machine_Mantissa = 24 then 120 else 111)
                 and Xs = (if Real'Machine_Mantissa = 24 then 325 else 327), "convert coverage");
      end Replay_Fixtures;
      procedure Properties is begin
         --  Given linear units, when reversed or combined, then Rust algebra properties hold.
         for I in 1 .. 10 loop U := Unit_Of (Part ("lbf in BTU_IT h k|m deg gal psi u|s mol", I, ' ')); for J in 1 .. 10 loop
               V := Unit_Of (Part ("lbf in BTU_IT h k|m deg gal psi u|s mol", J, ' '));
               Product (U, V, P, E); Assert (E.Kind = Ok, "product"); Product (V, U, Q, E); Assert (E.Kind = Ok and P = Q, "commutes");
               Assert (P.Dims = Dimension'[for K in U.Dims'Range => U.Dims (K) + V.Dims (K)], "dimensions");
               Quotient (U, V, Q, E); Assert (E.Kind = Ok, "quotient"); Power_Unit (V, -1, Inv, E); Assert (E.Kind = Ok, "inverse");
               Product (U, Inv, W, E); Assert (E.Kind = Ok and W = Q, "divide"); end loop; for N in 1 .. 3 loop
               Power_Unit (U, N, P, E); if E.Kind = Ok then Root (P, N, Q, E); Assert (E.Kind = Ok and Q = U, "root of power"); end if; end loop;
            Power_Unit (U, 0, P, E); Assert (E.Kind = Ok and P = One, "zero power"); end loop; for I in 1 .. 4 loop
            declare Pair : constant String := Part ("degF,degC K,degF psi,atm deg,rad", I, ' '); begin
               Conversion (Unit_Of (Part (Pair, 1, ',')), Unit_Of (Part (Pair, 2, ',')), C, E); Assert (E.Kind = Ok, "forward");
               Conversion (Unit_Of (Part (Pair, 2, ',')), Unit_Of (Part (Pair, 1, ',')), D, E); Assert (E.Kind = Ok, "reverse"); U := One; V := One; U.Factor := C.Ratio; V.Factor := D.Ratio;
               Product (U, V, W, E); Assert (E.Kind = Ok and W = One and C.Pi = -D.Pi, "inverse map"); Assert (C.Pi /= 0 or else (-C.Zero.Num) * C.Ratio.Num * D.Zero.Den =
                 D.Zero.Num * C.Zero.Den * C.Ratio.Den, "reverse zero"); end; end loop;
         --  Given integer root boundaries, when evaluated, then exactness agrees with Rust.
         for I in 1 .. 6 loop U := One; U.Factor.Num := (case I is when 1 => 1_000_000, when 2 => 999_999, when 3 | 4 => 10 ** 38, when others => Int128'Last);
            Root (U, (case I is when 1 | 2 => 3, when 3 | 6 => 2, when 4 => 19, when others => 1), W, E);
            Assert ((if I in 2 | 6 then E.Kind = Invalid_Input else E.Kind = Ok and then W.Factor.Num =
              (case I is when 1 | 4 => 100, when 3 => 10 ** 19, when others => Int128'Last)), "exact root boundary"); end loop;
         Root (One, Integer'Last, W, E); Assert (E.Kind = Ok and W = One, "large root degree"); Power_Unit (One, Integer'First, W, E); Assert (E.Kind = Ok and W = One, "minimum exponent");
         U := One; U.Factor.Num := 2 ** Real'Machine_Mantissa + 1; Factor_Value (U, Y, E);
         Assert (E.Kind = Ok and Y = 2.0 ** Real'Machine_Mantissa, "round tie down");
         U.Factor.Num := U.Factor.Num + 2; Factor_Value (U, Y, E);
         Assert (E.Kind = Ok and Y = 2.0 ** Real'Machine_Mantissa + 4.0, "round tie up");
      end Properties;
      procedure Run (Fixtures : Boolean) is begin if Fixtures then Replay_Fixtures; else Properties; end if;
      end Run;
   end Checks;
   package F32 is new Checks (Float, Single);
   package F64 is new Checks (Long_Float, To_Number);
   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is pragma Unreferenced (T); begin F32.Run (True); F64.Run (True); end Test_Replay;
   procedure Test_Properties (T : in out AUnit.Test_Fixtures.Test_Fixture) is pragma Unreferenced (T); begin F32.Run (False); F64.Run (False); end Test_Properties;
end Test_Algebra;
