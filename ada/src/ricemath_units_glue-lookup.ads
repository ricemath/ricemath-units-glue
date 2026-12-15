with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
   --  Prefix factors use the float algebra instance.
package Ricemath_Units_Glue.Lookup with SPARK_Mode => Off is
   type Unit_Row is record
      Symbol     : Text;
      Prefixable : Boolean;
      Value      : A.Unit;
   end record;
   Micro    : constant String :=
     Character'Val (16#C2#) & Character'Val (16#B5#);
   type Prefix is record
      Symbol, Name : Text;
      Exponent     : Integer;
   end record;
   --  Exact symbol first, then da and single-character prefixes; factor*=10**exponent.
   --  Units retain SI dimensions. Prefix_Not_Allowed/Unknown_Unit: byte 0;
   --  No_Value: exact factor overflow. Affine symbols are accepted as whole units.
   procedure Find_Unit
     (Symbol : String; Value : out A.Unit; Status : out Error);
   --  Exact SI prefix symbol; Unknown_Unit at byte 0 if absent.
   procedure Find_Prefix
     (Symbol : String; Value : out Prefix; Status : out Error);
   type Unit_Table is array (Positive range <>) of Unit_Row;
   Units    : constant Unit_Table;
   Prefixes : constant array (1 .. 25) of Prefix :=
     [(To_Text ("Q"), To_Text ("quetta"), 30),
      (To_Text ("R"), To_Text ("ronna"), 27),
      (To_Text ("Y"), To_Text ("yotta"), 24),
      (To_Text ("Z"), To_Text ("zetta"), 21),
      (To_Text ("E"), To_Text ("exa"), 18),
      (To_Text ("P"), To_Text ("peta"), 15),
      (To_Text ("T"), To_Text ("tera"), 12),
      (To_Text ("G"), To_Text ("giga"), 9),
      (To_Text ("M"), To_Text ("mega"), 6),
      (To_Text ("k"), To_Text ("kilo"), 3),
      (To_Text ("h"), To_Text ("hecto"), 2),
      (To_Text ("da"), To_Text ("deca"), 1),
      (To_Text ("d"), To_Text ("deci"), -1),
      (To_Text ("c"), To_Text ("centi"), -2),
      (To_Text ("m"), To_Text ("milli"), -3),
      (To_Text ("u"), To_Text ("micro"), -6),
      (To_Text (Micro), To_Text ("micro"), -6),
      (To_Text ("n"), To_Text ("nano"), -9),
      (To_Text ("p"), To_Text ("pico"), -12),
      (To_Text ("f"), To_Text ("femto"), -15),
      (To_Text ("a"), To_Text ("atto"), -18),
      (To_Text ("z"), To_Text ("zepto"), -21),
      (To_Text ("y"), To_Text ("yocto"), -24),
      (To_Text ("r"), To_Text ("ronto"), -27),
      (To_Text ("q"), To_Text ("quecto"), -30)];
private
   --  SI mapping defaults: coherent factor, no pi power, and no offset.
   function R
     (S  : String;
      D  : Dimension;
      F  : A.Rational := (1, 1);
      P  : Boolean := False;
      Pi : Integer := 0;
      O  : A.Rational := (0, 1)) return Unit_Row
   is ((To_Text (S), P, (D, F, Pi, O)));
   --  Same definitions and row order as the generated Rust table.
   Units : constant Unit_Table :=
     [R ("m", Length, P => True),
      R ("kg", Mass),
      R ("g", Mass, F => (1, 1000), P => True),
      R ("s", Time, P => True),
      R ("A", Current, P => True),
      R ("K", Temperature, P => True),
      R ("mol", Amount, P => True),
      R ("cd", Luminous_Intensity, P => True),
      R ("rad", Dimensionless, P => True),
      R ("sr", Dimensionless, P => True),
      R ("Hz", [0, 0, -1, 0, 0, 0, 0], P => True),
      R ("N", Force, P => True),
      R ("Pa", Pressure, P => True),
      R ("J", Energy, P => True),
      R ("W", Power, P => True),
      R ("C", [0, 0, 1, 1, 0, 0, 0], P => True),
      R ("V", [1, 2, -3, -1, 0, 0, 0], P => True),
      R ("F", [-1, -2, 4, 2, 0, 0, 0], P => True),
      R ("ohm", [1, 2, -3, -2, 0, 0, 0], P => True),
      R ("S", [-1, -2, 3, 2, 0, 0, 0], P => True),
      R ("Wb", [1, 2, -2, -1, 0, 0, 0], P => True),
      R ("T", [1, 0, -2, -1, 0, 0, 0], P => True),
      R ("H", [1, 2, -2, -2, 0, 0, 0], P => True),
      R ("degC", Temperature, O => (5463, 20)),
      R ("lm", Luminous_Intensity, P => True),
      R ("lx", [0, -2, 0, 0, 0, 0, 1], P => True),
      R ("Bq", [0, 0, -1, 0, 0, 0, 0], P => True),
      R ("Gy", [0, 2, -2, 0, 0, 0, 0], P => True),
      R ("Sv", [0, 2, -2, 0, 0, 0, 0], P => True),
      R ("kat", [0, 0, -1, 0, 0, 1, 0], P => True),
      R ("L", Volume, F => (1, 1000), P => True),
      R ("l", Volume, F => (1, 1000), P => True),
      R ("bar", Pressure, F => (100_000, 1), P => True),
      R ("min", Time, F => (60, 1)),
      R ("h", Time, F => (3600, 1)),
      R ("d", Time, F => (86400, 1)),
      R ("deg", Dimensionless, F => (1, 180), Pi => 1),
      R ("in", Length, F => (127, 5000)),
      R ("ft", Length, F => (381, 1250)),
      R ("mi", Length, F => (201_168, 125)),
      R ("lb", Mass, F => (45_359_237, 100_000_000)),
      R ("lbm", Mass, F => (45_359_237, 100_000_000)),
      R ("lbf", Force, F => (8_896_443_230_521, 2_000_000_000_000)),
      R ("psi", Pressure, F => (8_896_443_230_521, 1_290_320_000)),
      R ("atm", Pressure, F => (101_325, 1)),
      R ("torr", Pressure, F => (20265, 152)),
      R ("Torr", Pressure, F => (20265, 152)),
      R ("mmHg", Pressure, F => (26_664_477_483, 200_000_000)),
      R ("BTU_IT", Energy, F => (52_752_792_631, 50_000_000)),
      R ("Btu", Energy, F => (52_752_792_631, 50_000_000)),
      R ("cal_IT", Energy, F => (10467, 2500)),
      R ("kWh", Energy, F => (3_600_000, 1)),
      R ("hp", Power, F => (37_284_993_579_113_511, 50_000_000_000_000)),
      R ("gal", Volume, F => (473_176_473, 125_000_000_000)),
      R ("degR", Temperature, F => (5, 9)),
      R ("degF", Temperature, F => (5, 9), O => (45967, 100)),
      R ("delta_degC", Temperature),
      R ("delta_degF", Temperature, F => (5, 9))];
end Ricemath_Units_Glue.Lookup;
