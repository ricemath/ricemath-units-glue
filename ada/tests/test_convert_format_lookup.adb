with Ada.Strings.Fixed, Ada.Text_IO, Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay; use Fixture_Reader;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Float_Ops;
with Ricemath_Units_Glue.Convert, Ricemath_Units_Glue.Format, Ricemath_Units_Glue.Lookup;
package body Test_Convert_Format_Lookup is
   function Part (S : String; N : Positive; Sep : Character) return String is
     (Field (String'[for C of S => (if C = Sep then Character'Val (9) else C)], N));
   function Single (S : String) return Float is
      function Cast is new Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   begin
      if S in "NaN" | "nan" then return Cast (16#7fc0_0000#);
      elsif S = "inf" then return Cast (16#7f80_0000#);
      elsif S = "-inf" then return Cast (16#ff80_0000#);
      else return Float'Value (S); end if;
   end Single;
   generic
      type Real is digits <>;
      with function Number (S : String) return Real;
   package Checks is
      procedure Run (Fixtures : Boolean);
   end Checks;
   package body Checks is
      package A is new Ricemath_Units_Glue.Algebra (Real); use A;
      package C is new Ricemath_Units_Glue.Convert (A);
      package Fmt is new Ricemath_Units_Glue.Format (A);
      package L is new Ricemath_Units_Glue.Lookup (A);
      use type L.Prefix;
      package Ops is new Ricemath_Units_Glue.Float_Ops (Real);
      function Rat (S : String) return Rational is
        (Int128'Value (Part (S, 1, '/')), Int128'Value (Part (S, 2, '/')));
      function Decode (S : String) return Unit is
        ([for I in 1 .. Base_Count => Integer'Value (Part (Part (S, 1, ';'), I, ','))],
         Rat (Part (S, 2, ';')), Integer'Value (Part (S, 3, ';')), Rat (Part (S, 4, ';')));
      function Unit_Of (S : String) return Unit is
         U, V, W : Unit := One;
         E : Error;
         I : Positive := 1;
      begin
         if S = "1" then return U; end if;
         if Ada.Strings.Fixed.Index (S, " ") = 0
           and then Ada.Strings.Fixed.Index (S, "|") = 0
           and then Ada.Strings.Fixed.Index (S, "^") = 0 then
            L.Find_Unit (S, U, E); Assert (E.Kind = Ok, S); return U;
         end if;
         while Part (S, I, ' ') /= "" loop
            declare
               Item : constant String := Part (S, I, ' ');
               Base : constant String := Part (Item, 1, '^');
               Tail : constant String := Part (Base, 2, '|');
               Sym : constant String := (if Tail = "" then Base else Part (Base, 1, '|') & Tail);
               Exp : constant String := Part (Item, 2, '^');
            begin
               L.Find_Unit (Sym, V, E); Assert (E.Kind = Ok, Sym);
               Power_Unit (V, (if Exp = "" then 1 else Integer'Value (Exp)), W, E);
               Assert (E.Kind = Ok, Item); Product (U, W, V, E);
               Assert (E.Kind = Ok, S); U := V; I := I + 1;
            end;
         end loop;
         return U;
      end Unit_Of;
      function Code (E : Error) return String is
        (case E.Kind is when Ok => "-", when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when No_Value => "NoValue", when Dimension_Mismatch => "DimensionMismatch",
         when Unknown_Unit => "UnknownUnit@0", when Prefix_Not_Allowed => "PrefixNotAllowed@0",
         when others => "unexpected");
      procedure Exact_Row (R : String; Counts : in out Dimension) is
         Name : constant String := Field (R, 1);
         Args : constant String := Field (R, 2);
         Want : constant String := Field (R, 4);
         U : Unit; E : Error; P : L.Prefix; V : Rational; Txt : Text;
         Buf : String (1 .. Max_Text) := [others => '?']; N : Natural;
         D : Dimension; Index : Positive;
         function Digits_Of (K : Integer) return String is
           (Ada.Strings.Fixed.Trim (K'Image, Ada.Strings.Both));
      begin
         if Name = "find_unit" then Index := 1; L.Find_Unit (Args, U, E);
         elsif Name = "find_prefix" then Index := 2; L.Find_Prefix (Args, P, E);
         elsif Name = "symbol_of" then Index := 3; Fmt.Symbol_Of (Unit_Of (Args), Txt, E);
         elsif Name = "format_base" then Index := 4;
            D := [for I in 1 .. Base_Count => Integer'Value (Part (Args, I, ','))];
            Fmt.Format_Base (D, Buf (1 .. Natural'Value (Part (Args, 8, ','))), N, E);
         elsif Name = "convert_exact" then Index := 5;
            C.Convert_Exact (Rat (Part (Args, 1, ',')), Unit_Of (Part (Args, 2, ',')),
              Unit_Of (Part (Args, 3, ',')), V, E);
         else return; end if;
         Counts (Index) := Counts (Index) + 1;
         Assert (Code (E) = Field (R, 3), R & " " & Message (E));
         if E.Kind /= Ok then
            if Name = "format_base" then Assert (Buf = String'(1 .. Max_Text => '?'), "atomic"); end if;
            return;
         end if;
         if Name = "find_unit" then
            Assert (U = Decode (Want), R);
            if Field (R, 5) /= "-" then
               declare Y : Real; begin Factor_Value (U, Y, E);
                  Assert (E.Kind = Ok and then abs (Long_Float (Y) - To_Number (Field (R, 5)))
                    <= 8.0 * Long_Float (Ops.Epsilon) * abs To_Number (Field (R, 5)), "X " & R);
               end;
            end if;
         elsif Name = "find_prefix" then
            Assert (Image (P.Symbol) & "|" & Image (P.Name) & "|" & Digits_Of (P.Exponent) = Want, R);
         elsif Name = "symbol_of" then Assert (Image (Txt) = Want, R);
         elsif Name = "format_base" then Assert (Buf (1 .. N) = Want, R);
         else Assert (V = Rat (Want), R); end if;
      end Exact_Row;
      procedure Fixtures is
         File : Ada.Text_IO.File_Type;
         Counts : Dimension := [others => 0];
         Count, Errors, Xs : Natural := 0;
         Y : Real; E : Error;
      begin
         --  Given generated rows, when run in both precisions, then exact/O/X results and errors match.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/fixtures/exact.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            Exact_Row (Ada.Text_IO.Get_Line (File), Counts);
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Counts = Dimension'[156, 31, 68, 60, 16, 0, 0], "exact coverage");
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/fixtures/" &
           (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv"));
         while not Ada.Text_IO.End_Of_File (File) loop
            declare R : constant String := Ada.Text_IO.Get_Line (File);
               Args : constant String := Field (R, 3);
            begin
               if Field (R, 1) = "convert" then
                  Count := Count + 1;
                  C.Convert (Number (Field (R, 2)), Unit_Of (Part (Args, 1, ',')),
                    Unit_Of (Part (Args, 2, ',')), Y, E);
                  Assert (Code (E) = Field (R, 4), R & " " & Message (E));
                  if E.Kind = Ok then
                     Assert (Replay.Row_Ok (R, Long_Float (Y), Long_Float (Ops.Epsilon),
                       Long_Float (Ops.Tiny)), R);
                     if Field (R, 8) /= "-" then Xs := Xs + 1; end if;
                  else Errors := Errors + 1; end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = 452 and Errors = (if Real'Machine_Mantissa = 24 then 120 else 111)
           and Xs = (if Real'Machine_Mantissa = 24 then 325 else 327), "float coverage");
      end Fixtures;
      procedure More_Properties is
         U, V, W, Scale : Unit := One;
         E : Error; P : L.Prefix; R, Input : Rational; X, Y, Exact : Real;
         --  Use exact IEEE input via a scaled integral mantissa, with no decimal rounding.
         function Rational_Input (Value : Real) return Rational is
            Exp : constant Integer := Real'Exponent (Value) - Real'Machine_Mantissa;
            Mantissa : constant Int128 := Int128 (Real'Scaling (Value, -Exp));
         begin
            return (if Exp < 0 then Rational'(Mantissa, 2**(-Exp))
                    else Rational'(Mantissa * 2**Exp, 1));
         end Rational_Input;
      begin
         --  Given prefixed units, when looked up, then the exact algebraic product agrees.
         for I in 1 .. 6 loop
            declare Prefix : constant String := Part ("k m h µ u da", I, ' ');
               Base : constant String := Part ("m g Pa s s m", I, ' ');
            begin
               L.Find_Prefix (Prefix, P, E); Assert (E.Kind = Ok, "prefix");
               Scale.Factor := (if P.Exponent >= 0 then Rational'(10**P.Exponent, 1)
                                else Rational'(1, 10**(-P.Exponent)));
               L.Find_Unit (Base, V, E); Product (Scale, V, W, E);
               L.Find_Unit (Prefix & Base, U, E); Assert (E.Kind = Ok and U = W, "prefixed product");
            end;
         end loop;
         --  Given exact binary inputs, when float and rational conversions run, then rounded results agree.
         for I in 1 .. 4 loop
            U := Unit_Of (Part ("m psi BTU_IT gal", I, ' '));
            V := Unit_Of (Part ("ft Pa J L", I, ' '));
            for J in 1 .. 4 loop
               X := Real (Long_Float'Value (Part ("0.1 1.0 1234.5678 -2.5", J, ' ')));
               Input := Rational_Input (X); C.Convert_Exact (Input, U, V, R, E);
               Assert (E.Kind = Ok, "exact conversion");
               Scale := One; Scale.Factor := R; Factor_Value (Scale, Exact, E);
               Assert (E.Kind = Ok, "exact rounding"); C.Convert (X, U, V, Y, E);
               Assert (E.Kind = Ok and then abs (Y - Exact) <= 4.0 * Ops.Epsilon * abs Exact, "exact agreement");
            end loop;
         end loop;
         --  Given the last valid string index, when one byte is written, then index math stays in range.
         declare Buf : String (Positive'Last .. Positive'Last) := "?"; N : Natural; begin
            Fmt.Format_Base (Dimensionless, Buf, N, E);
            Assert (E.Kind = Ok and then N = 1 and then Buf = "1", "last string index");
         end;
      end More_Properties;
      procedure Properties is
         U, V, P : Unit; E : Error; X, Y, Z : Real; R : Rational; Txt : Text;
         Buf : String (5 .. 132) := [others => '?']; N, M : Natural;
         type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
         function Bits is new Ada.Unchecked_Conversion (Real, Bytes);
         Values : constant array (1 .. 6) of Long_Float := [0.1, 1.0, 1234.5678, -2.5, 0.0, -0.0];
         type Dims is array (Positive range <>) of Dimension;
         Dimensions : constant Dims := [Dimensionless, Mass, Length, Time, Current, Temperature,
           Amount, Luminous_Intensity, Area, Volume, Speed, Force, Pressure, Energy, Power,
           [others => Integer'First], [others => Integer'Last]];
      begin
         --  Given linear pairs, when converted twice, then values round trip within two eps.
         for I in 1 .. 4 loop
            U := Unit_Of (Part ("m psi BTU_IT gal", I, ' '));
            V := Unit_Of (Part ("ft Pa J L", I, ' '));
            for Input of Values loop
               X := Real (Input); C.Convert (X, U, V, Y, E); Assert (E.Kind = Ok, "forward");
               C.Convert (Y, V, U, Z, E); Assert (E.Kind = Ok and then
                 abs (Z - X) <= 2.0 * Ops.Epsilon * abs X, "round trip");
            end loop;
         end loop;
         --  Given rounded temperature zero points, when converted, then the result is exact zero.
         for I in 1 .. 2 loop
            U := Unit_Of ((if I = 1 then "degF" else "K"));
            C.Convert (Real (Long_Float'(if I = 1 then 32.0 else 273.15)), U, Unit_Of ("degC"), Y, E);
            Assert (E.Kind = Ok and Y = 0.0, "zero point");
         end loop;
         --  Given each unit and prefix row, when looked up, then exact rows win and aliases use first match.
         for Row of L.Units loop
            L.Find_Unit (Image (Row.Symbol), U, E); Assert (E.Kind = Ok and U = Row.Value, "own row");
            Fmt.Symbol_Of (U, Txt, E); Assert (E.Kind = Ok, "symbol");
            for First of L.Units loop
               if First.Value = U then Assert (First.Symbol = Txt, "first alias"); exit; end if;
            end loop;
            for Input of Values loop
               X := Real (Input); C.Convert (X, U, U, Y, E);
               Assert (E.Kind = Ok and then Bits (Y) = Bits (X), "identity");
            end loop;
         end loop;
         for Prefix of L.Prefixes loop
            declare Got : L.Prefix; begin L.Find_Prefix (Image (Prefix.Symbol), Got, E);
               Assert (E.Kind = Ok and then Got = Prefix, "own prefix"); end;
         end loop;
         --  Given extreme dimensions, when buffers are short/exact/ample, then writes are atomic and bounded.
         for D of Dimensions loop
            Buf := [others => '?']; Fmt.Format_Base (D, Buf, N, E); Assert (E.Kind = Ok, "ample");
            Assert ((for all Ch of Buf (5 .. 4 + N) =>
              Ch in '0' .. '9' | '^' | '-' | '*' | 'k' | 'g' | 'm' | 's' | 'A' | 'K' | 'o' | 'l' | 'c' | 'd'), "grammar bytes");
            Assert ((for all Ch of Buf (5 + N .. Buf'Last) => Ch = '?'), "suffix");
            declare Short : String (1 .. N - 1) := [others => '?']; Exact : String (1 .. N); begin
               Fmt.Format_Base (D, Short, M, E);
               Assert (E = Invalid ("buf", "is too short for the text") and then
                 (for all Ch of Short => Ch = '?'), "short");
               Fmt.Format_Base (D, Exact, M, E);
               Assert (E.Kind = Ok and then M = N and then Exact = Buf (5 .. 4 + N), "exact");
            end;
         end loop;
         --  Given compound lbf/in**2, when a symbol is requested, then psi is found.
         Power_Unit (Unit_Of ("in"), -2, V, E); Product (Unit_Of ("lbf"), V, P, E);
         Fmt.Symbol_Of (P, Txt, E); Assert (E.Kind = Ok and Image (Txt) = "psi", "compound");
         U := Unit_Of ("km"); Fmt.Symbol_Of (U, Txt, E);
         Assert (E = Invalid ("u", "no unit of the table is equal"), "absent symbol");
         declare Sym : constant String (3 .. 4) := "km"; begin
            L.Find_Unit (Sym, V, E); Assert (E.Kind = Ok and V = U, "symbol bounds");
         end;
         --  Given forbidden/empty symbols, when looked up, then positions remain byte zero.
         L.Find_Unit ("mkg", U, E); Assert (E = Error'(Prefix_Not_Allowed, 0), "mkg");
         L.Find_Unit ("kdegC", U, E); Assert (E = Error'(Prefix_Not_Allowed, 0), "kdegC");
         L.Find_Unit ("", U, E); Assert (E = Error'(Unknown_Unit, 0), "empty");
         --  Given invalid values or dimensions, when converting, then Rust error precedence holds.
         C.Convert (Number ("NaN"), Unit_Of ("m"), Unit_Of ("s"), Y, E);
         Assert (E = Invalid ("value", "must be finite"), "nonfinite first");
         C.Convert (1.0, Unit_Of ("m"), Unit_Of ("s"), Y, E);
         Assert (E.Kind = Dimension_Mismatch, "float dimensions");
         C.Convert_Exact ((1, 1), Unit_Of ("m"), Unit_Of ("s"), R, E);
         Assert (E.Kind = Dimension_Mismatch, "exact dimensions");
         C.Convert_Exact ((0, 1), Unit_Of ("deg"), Unit_Of ("rad"), R, E);
         Assert (E = Error'(No_Value, To_Text ("the conversion contains a nonzero power of pi")), "pi");
      end Properties;
      procedure Run (Fixtures : Boolean) is
      begin
         if Fixtures then Checks.Fixtures; else Properties; More_Properties; end if;
      end Run;
   end Checks;
   package Single_Checks is new Checks (Float, Single);
   package Double_Checks is new Checks (Long_Float, To_Number);
   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Single_Checks.Run (True); Double_Checks.Run (True);
   end Test_Replay;
   procedure Test_Properties (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Single_Checks.Run (False); Double_Checks.Run (False);
   end Test_Properties;
end Test_Convert_Format_Lookup;
