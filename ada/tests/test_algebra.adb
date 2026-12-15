with Ada.Strings.Fixed, Ada.Strings.Unbounded, Ada.Text_IO, Ada.Unchecked_Conversion;
with Interfaces;
use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay; use Fixture_Reader;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Float_Ops;
with Ricemath_Units_Glue.Parse, Ricemath_Units_Glue.Signature;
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
      package L is new Ricemath_Units_Glue.Lookup (A);
      package Parser is new Ricemath_Units_Glue.Parse (A);
      package Sig is new Ricemath_Units_Glue.Signature (A); use type Sig.Argument;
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
         when Syntax => "Syntax@" & Ada.Strings.Fixed.Trim (E.Syntax_Position'Image, Ada.Strings.Both),
         when Affine_In_Compound => "AffineInCompound@" & Ada.Strings.Fixed.Trim (E.Position'Image, Ada.Strings.Both),
         when No_Value => "NoValue", when Dimension_Mismatch => "DimensionMismatch", when Unknown_Unit => "UnknownUnit@" & Ada.Strings.Fixed.Trim (E.Position'Image, Ada.Strings.Both), when Prefix_Not_Allowed => "PrefixNotAllowed@" & Ada.Strings.Fixed.Trim (E.Position'Image, Ada.Strings.Both));
      U, V, W, P, Q, Inv : Unit := One; C, D : Conversion_Map; E : Error; Y : Real; Count, Factors, Errors, Converts, Convert_Errors, Xs : Natural := 0; F : Ada.Text_IO.File_Type;
      Extra_Counts : Dimension := [others => 0];
      Parse_Count, Parse_Errors, Text_Count, Text_Errors : Natural := 0;
      Signature_Counts : Dimension := [others => 0];
      function Trim (N : Natural) return String is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));
      function Role_Text (Arg : Sig.Argument) return String is (if Arg.Mode = Input then "input" else "output");
      procedure Signature_Row (R : String) is
         Name : constant String := Field (R, 1); Args : constant String := Field (R, 2);
         Want : constant String := Field (R, 4); First, Last, Index : Natural;
         Got : Unbounded_String;
      begin
         if Name not in "arguments" | "find_argument" | "check_argument" then return; end if;
         if Name = "arguments" then Index := 1;
            Sig.Arguments (Part (Args, 1, ','), Part (Args, 2, ','), Part (Args, 3, ','), First, Last, E);
         else
            Index := (if Name = "find_argument" then 2 else 3);
            Sig.Find_Argument (Part (Args, 1, ','), Part (Args, 2, ','), Part (Args, 3, ','), Part (Args, 4, ','), First, E);
            if E.Kind = Ok and Name = "check_argument" then Sig.Check_Argument (Sig.Data.Table (First), Unit_Of (Part (Args, 5, ',')), C, E); end if;
         end if;
         Signature_Counts (Index) := Signature_Counts (Index) + 1;
         Assert (Code (E) = Field (R, 3), R & Message (E));
         if E.Kind /= Ok then return; end if;
         if Index = 1 then
            Got := To_Unbounded_String (Trim (Last - First + 1) & "|");
            for I in First .. Last loop
               if I /= First then Append (Got, ","); end if;
               Append (Got, Image (Sig.Data.Table (I).Name) & ":" & Role_Text (Sig.Data.Table (I)));
            end loop; Assert (To_String (Got) = Want, R);
         elsif Index = 2 then
            declare Arg : constant Sig.Argument := Sig.Data.Table (First); begin
               Assert (Role_Text (Arg) & "|" & Image (Arg.Stated) & "|" & Image (Arg.Expression) =
                 Part (Want, 1, '|') & "|" & Part (Want, 2, '|') & "|" & Part (Want, 3, '|'), R);
               Assert (Arg.Value = Decode (Part (Want, 4, '|')), R);
            end;
         else Assert (C = Conversion_Map'(Rat (Part (Want, 1, ';')), Integer'Value (Part (Want, 2, ';')), Rat (Part (Want, 3, ';'))), R);
         end if;
      end Signature_Row;
      procedure Parse_Row (R : String) is begin
         if Field (R, 1) /= "parse_unit" then return; end if;
         Parse_Count := Parse_Count + 1; Parser.Parse_Unit (Field (R, 2), W, E);
         Assert (Code (E) = Field (R, 3), R & Message (E));
         if E.Kind = Ok then Assert (W = Decode (Field (R, 4)), R);
            if Field (R, 5) /= "-" then Factor_Value (W, Y, E);
               Assert (E.Kind = Ok and then abs (Long_Float (Y) - To_Number (Field (R, 5))) <= 8.0 * Long_Float (Ops.Epsilon) * abs To_Number (Field (R, 5)), R); end if;
         else Parse_Errors := Parse_Errors + 1; end if;
      end Parse_Row;
      procedure Extra_Row (R : String) is Name : constant String := Field (R, 1); Args : constant String := Field (R, 2); Want : constant String := Field (R, 4);
         Buf : String (1 .. Max_Text) := [others => '?']; N : Natural; Txt : Text; Prefix : L.Prefix; Value : Rational; Index : Positive; begin if Name = "find_unit" then Index := 1; L.Find_Unit (Args, W, E);
         elsif Name = "find_prefix" then Index := 2; L.Find_Prefix (Args, Prefix, E); elsif Name = "symbol_of" then Index := 3; Fmt.Symbol_Of (Unit_Of (Args), Txt, E); elsif Name = "format_base" then Index := 4; Fmt.Format_Base
           ([for I in 1 .. Base_Count => Integer'Value (Part (Args, I, ','))], Buf (1 .. Natural'Value (Part (Args, 8, ','))), N, E); elsif Name = "convert_exact" then Index := 5;
            Cvt.Convert_Exact (Rat (Part (Args, 1, ',')), Unit_Of (Part (Args, 2, ',')), Unit_Of (Part (Args, 3, ',')), Value, E); else return; end if;
         Extra_Counts (Index) := Extra_Counts (Index) + 1; Assert (Code (E) = Field (R, 3), R & Message (E)); if E.Kind = Ok then case Index is when 1 => Assert (W = Decode (Want), R);
                  if Field (R, 5) /= "-" then Factor_Value (W, Y, E); Assert (E.Kind = Ok and then abs (Long_Float (Y) - To_Number (Field (R, 5))) <= 8.0 * Long_Float (Ops.Epsilon) * abs To_Number (Field (R, 5)), "X " & R); end if;
               when 2 => Assert (Image (Prefix.Symbol) & "|" & Image (Prefix.Name) & "|" & Ada.Strings.Fixed.Trim (Prefix.Exponent'Image, Ada.Strings.Both) = Want, R); when 3 => Assert (Image (Txt) = Want, R);
               when 4 => Assert (Buf (1 .. N) = Want, R); when others => Assert (Value = Rat (Want), R); end case; elsif Index = 4 then Assert ((for all Ch of Buf => Ch = '?'), "atomic"); end if; end Extra_Row;
      procedure Replay_Fixtures is begin
         --  Given generated rows, when replayed in each precision, then exact results and O/X bounds match.
         for Data of Definitions loop declare R : constant String := To_String (Data); Name : constant String := Field (R, 1); Args : constant String := Field (R, 2); begin
               Extra_Row (R); Parse_Row (R); Signature_Row (R);
               if Name in "product" | "quotient" | "power" | "root" | "conversion" then Count := Count + 1; U := Unit_Of (Part (Args, 1, ','));
                  if Name = "power" then Power_Unit (U, Integer'Value (Part (Args, 2, ',')), W, E); elsif Name = "root" then Root (U, Integer'Value (Part (Args, 2, ',')), W, E); else
                     V := Unit_Of (Part (Args, 2, ',')); if Name = "product" then Product (U, V, W, E);
                     elsif Name = "quotient" then Quotient (U, V, W, E); else Conversion (U, V, C, E); end if; end if; Assert (Code (E) = Field (R, 3), R & Message (E)); if E.Kind = Ok then
                     if Name = "conversion" then Assert (C = Conversion_Map'(Rat (Part (Field (R, 4), 1, ';')),
                          Integer'Value (Part (Field (R, 4), 2, ';')), Rat (Part (Field (R, 4), 3, ';'))), R); else Assert (W = Decode (Field (R, 4)), R); if Field (R, 5) /= "-" then
                           Factor_Value (W, Y, E); Assert (E.Kind = Ok and then abs (Long_Float (Y) - To_Number (Field (R, 5)))
                             <= 8.0 * Long_Float (Ops.Epsilon) * abs To_Number (Field (R, 5)), "route X " & R); end if; end if; end if; end if; end; end loop;
         Assert (Signature_Counts = Dimension'[33, 89, 33, 0, 0, 0, 0], "signature coverage");
         Assert (Parse_Count = 112 and Parse_Errors = 41, "parse coverage");
         Assert (Extra_Counts = Dimension'[156, 31, 68, 60, 16, 0, 0], "extra coverage");
         Assert (Count = 110, "exact coverage"); Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "tests/fixtures/" & (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv"));
         while not Ada.Text_IO.End_Of_File (F) loop declare R : constant String := Ada.Text_IO.Get_Line (F); begin if Field (R, 1) = "convert_text" then
                  Text_Count := Text_Count + 1; Parser.Convert_Text (Number (Field (R, 2)), Part (Field (R, 3), 1, ','), Part (Field (R, 3), 2, ','), Y, E);
                  Assert (Code (E) = Field (R, 4), R & Message (E));
                  if E.Kind = Ok then Assert (Replay.Row_Ok (R, Long_Float (Y), Long_Float (Ops.Epsilon), Long_Float (Ops.Tiny)), R);
                  else Text_Errors := Text_Errors + 1; end if;
               elsif Field (R, 1) in "factor_value" | "convert" then
                  if Field (R, 1) = "factor_value" then Factors := Factors + 1; Factor_Value (Unit_Of (Field (R, 3)), Y, E);
                  else Converts := Converts + 1; Cvt.Convert (Number (Field (R, 2)), Unit_Of (Part (Field (R, 3), 1, ',')), Unit_Of (Part (Field (R, 3), 2, ',')), Y, E); end if; Assert (Code (E) = Field (R, 4), R);
                  if E.Kind = Ok then Assert (Replay.Row_Ok (R, Long_Float (Y), Long_Float (Ops.Epsilon), Long_Float (Ops.Tiny)), R); if Field (R, 1) = "convert" and Field (R, 8) /= "-" then Xs := Xs + 1; end if;
                  elsif Field (R, 1) = "convert" then Convert_Errors := Convert_Errors + 1; else Errors := Errors + 1; end if; end if; end;
         end loop; Ada.Text_IO.Close (F); Assert (Factors = 98 and Errors = (if Real'Machine_Mantissa = 24 then 1 else 0), "factor coverage");
         Assert (Text_Count = 28 and Text_Errors = (if Real'Machine_Mantissa = 24 then 11 else 10), "text coverage");
         Assert (Converts = 452 and Convert_Errors = (if Real'Machine_Mantissa = 24 then 120 else 111)
                 and Xs = (if Real'Machine_Mantissa = 24 then 325 else 327), "convert coverage");
      end Replay_Fixtures;
      procedure Parser_Properties is
         First, Last, Found, Covered : Natural := 0;
      begin
         --  Given table rows, when parsed and selected, then identities and first matches hold.
         for Row of L.Units loop Parser.Parse_Unit (Image (Row.Symbol), U, E); Assert (E.Kind = Ok and U = Row.Value, "symbol parses"); end loop;
         Parser.Parse_Unit (" kg * m / s ^ 2 ", U, E); Assert (E.Kind = Ok, "spaces");
         Parser.Parse_Unit ("kg*m/s^2", V, E); Assert (E.Kind = Ok and U = V, "spaces invariant");
         Parser.Parse_Unit ("m/s*s", U, E); Parser.Parse_Unit ("(m/s)*s", V, E); Assert (E.Kind = Ok and U = V, "left to right");
         Parser.Parse_Unit ("BTU_IT/(h*ft^2*degF)", U, E); Assert (E = Error'(Affine_In_Compound, 15), "affine position");
         for I in Sig.Data.Table'Range loop declare Arg : constant Sig.Argument := Sig.Data.Table (I); begin
            Sig.Find_Argument (Image (Arg.Krate), Image (Arg.Func), Image (Arg.Variant), Image (Arg.Name), Found, E);
            Assert (E.Kind = Ok and then Found <= I and then Sig.Data.Table (Found) = Arg, "first matching argument");
            Assert ((for all J in 1 .. Found - 1 => not (Sig.Data.Table (J).Krate = Arg.Krate and Sig.Data.Table (J).Func = Arg.Func
              and Sig.Data.Table (J).Variant = Arg.Variant and Sig.Data.Table (J).Name = Arg.Name)), "first duplicate");
            Sig.Check_Argument (Arg, Arg.Value, C, E); Assert (E.Kind = Ok and C = Conversion_Map'((1, 1), 0, (0, 1)), "identity map");
            if I > Covered then Sig.Arguments (Image (Arg.Krate), Image (Arg.Func), Image (Arg.Variant), First, Last, E);
               Assert (E.Kind = Ok and First = I and Last >= First, "contiguous run"); Covered := Last; end if;
         end; end loop;
         Assert (Covered = Sig.Data.Table'Last, "run coverage");
         for K_Missing in 1 .. 4 loop
            declare Missing : constant Text := To_Text (Part (",not_in_signature_table, ,λ", K_Missing, ',')); begin
            declare Arg : constant Sig.Argument := Sig.Data.Table (1); begin
               for K in 1 .. 4 loop Sig.Find_Argument
                 ((if K = 1 then Image (Missing) else Image (Arg.Krate)),
                  (if K <= 2 then Image (Missing) else Image (Arg.Func)),
                  (if K <= 3 then Image (Missing) else Image (Arg.Variant)), Image (Missing), Found, E);
                  Assert (E = Invalid (Part ("krate,function,variant,name", K, ','), "not in the signature table"), "lookup error order");
               end loop;
            end;
         end; end loop;
      end Parser_Properties;
      procedure Properties is begin
         Parser_Properties;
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
      procedure Format_Check (D : Dimension) is Buf : String (5 .. 132) := [others => '?']; N, M : Natural; begin Fmt.Format_Base (D, Buf, N, E); Assert (E.Kind = Ok, "ample");
         Assert ((for all Ch of Buf (5 + N .. Buf'Last) => Ch = '?'), "suffix"); Assert ((for all Ch of Buf (5 .. 4 + N) => Ch in '0' .. '9' | '^' | '-' | '*' | 'k' | 'g' | 'm' | 's' | 'A' | 'K' | 'o' | 'l' | 'c' | 'd'), "grammar");
         declare Short : String (1 .. N - 1) := [others => '?']; Exact : String (1 .. N); begin Fmt.Format_Base (D, Short, M, E); Assert (E = Invalid ("buf", "is too short for the text") and then (for all Ch of Short => Ch = '?'), "short");
            Fmt.Format_Base (D, Exact, M, E); Assert (E.Kind = Ok and M = N and Exact = Buf (5 .. 4 + N), "exact"); end; end Format_Check; procedure Extra_Properties is Txt : Text; Prefix : L.Prefix; R, Input : Rational; X, Z, Exact : Real;
         type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8; function Bits is new Ada.Unchecked_Conversion (Real, Bytes); begin
         --  Given table rows, when looked up, then exact symbols win, aliases use the first row, and identity preserves bits.
         for Row of L.Units loop U := Row.Value; Fmt.Symbol_Of (U, Txt, E); Assert (E.Kind = Ok, "symbol"); for First of L.Units loop if First.Value = U then Assert (First.Symbol = Txt, "first alias"); exit; end if; end loop;
            for J in 1 .. 6 loop X := Real (Long_Float'Value (Part ("0.1 1.0 1234.5678 -2.5 0.0 -0.0", J, ' ')));
               Cvt.Convert (X, U, U, Y, E); Assert (E.Kind = Ok and then Bits (X) = Bits (Y), "identity"); end loop; Format_Check (U.Dims); end loop;
         for I in 1 .. 6 loop declare Sym : constant String := (if I = 4 then L.Micro else Part ("k m h u u da", I, ' ')); Base : constant String := Part ("m g Pa s s m", I, ' '); begin
            L.Find_Prefix (Sym, Prefix, E); Assert (E.Kind = Ok, "prefix"); W := One; W.Factor := (if Prefix.Exponent >= 0 then Rational'(10**Prefix.Exponent, 1) else Rational'(1, 10**(-Prefix.Exponent)));
            Product (W, Unit_Of (Base), V, E); Assert (E.Kind = Ok, "prefix product"); L.Find_Unit (Sym & Base, U, E); Assert (E.Kind = Ok and U = V, "prefixed unit"); end; end loop;
         --  Given binary inputs, when converted exactly and back, then rounded values meet the Rust bounds.
         for I in 1 .. 4 loop U := Unit_Of (Part ("m psi BTU_IT gal", I, ' ')); V := Unit_Of (Part ("ft Pa J L", I, ' ')); for J in 1 .. 6 loop X := Real (Long_Float'Value (Part ("0.1 1.0 1234.5678 -2.5 0.0 -0.0", J, ' ')));
               declare Exp : constant Integer := Real'Exponent (X) - Real'Machine_Mantissa; Mantissa : constant Int128 := Int128 (Real'Scaling (X, -Exp)); begin
                  Input := (if Exp < 0 then Rational'(Mantissa, 2**(-Exp)) else Rational'(Mantissa * 2**Exp, 1)); end;
               Cvt.Convert_Exact (Input, U, V, R, E); Assert (E.Kind = Ok, "exact conversion"); W := One; W.Factor := R; Factor_Value (W, Exact, E); Assert (E.Kind = Ok, "round exact");
               Cvt.Convert (X, U, V, Y, E); Assert (E.Kind = Ok and then abs (Y - Exact) <= 4.0 * Ops.Epsilon * abs Exact, "exact agreement");
               Cvt.Convert (Y, V, U, Z, E); Assert (E.Kind = Ok and then abs (Z - X) <= 2.0 * Ops.Epsilon * abs X, "round trip"); end loop; end loop;
         for I in 1 .. 2 loop Cvt.Convert (Real (Long_Float'(if I = 1 then 32.0 else 273.15)), Unit_Of ((if I = 1 then "degF" else "K")), Unit_Of ("degC"), Y, E); Assert (E.Kind = Ok and Y = 0.0, "zero"); end loop;
         Format_Check (Dimensionless); Format_Check (Area); Format_Check (Volume); Format_Check (Speed); Format_Check ([others => Integer'First]); Format_Check ([others => Integer'Last]);
         declare Buf : String (Positive'Last .. Positive'Last) := "?"; N : Natural; begin Fmt.Format_Base (Dimensionless, Buf, N, E); Assert (E.Kind = Ok and N = 1 and Buf = "1", "last index"); end;
         --  Given exceptional inputs, when called, then the Rust error order and texts are retained.
         for I in 1 .. 3 loop Cvt.Convert (Number (Part ("NaN inf -inf", I, ' ')), Unit_Of ("m"), Unit_Of ("s"), Y, E); Assert (E = Invalid ("value", "must be finite"), "nonfinite first"); end loop;
         Cvt.Convert_Exact ((0, 1), Unit_Of ("deg"), Unit_Of ("rad"), R, E); Assert (E = Error'(No_Value, To_Text ("the conversion contains a nonzero power of pi")), "pi");
         Cvt.Convert_Exact ((Int128'Last, 1), Unit_Of ("km"), Unit_Of ("m"), R, E); Assert (E = Too_Large, "overflow");
         Power_Unit (Unit_Of ("in"), -2, V, E); Product (Unit_Of ("lbf"), V, U, E); Fmt.Symbol_Of (U, Txt, E); Assert (E.Kind = Ok and Image (Txt) = "psi", "compound");
         declare Sym : constant String (3 .. 4) := "km"; begin L.Find_Unit (Sym, U, E); Assert (E.Kind = Ok and U = Unit_Of ("km"), "symbol bounds"); end; end Extra_Properties;
      procedure Run (Fixtures : Boolean) is begin if Fixtures then Replay_Fixtures; else Properties; Extra_Properties; end if;
      end Run;
   end Checks;
   package F32 is new Checks (Float, Single);
   package F64 is new Checks (Long_Float, To_Number);
   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is pragma Unreferenced (T); begin F32.Run (True); F64.Run (True); end Test_Replay;
   procedure Test_Properties (T : in out AUnit.Test_Fixtures.Test_Fixture) is pragma Unreferenced (T); begin F32.Run (False); F64.Run (False); end Test_Properties;
end Test_Algebra;
