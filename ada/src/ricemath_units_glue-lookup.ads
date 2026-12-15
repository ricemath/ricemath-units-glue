with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
package Ricemath_Units_Glue.Lookup with
    SPARK_Mode => Off  --  Prefix factors use the float algebra instance.
is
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
   --  Transcribed mechanically from the generated Rust tables; same row order.
   Units    : constant array (1 .. 58) of Unit_Row :=
     [(To_Text ("m"), True, ([0, 1, 0, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("kg"), False, ([1, 0, 0, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("g"), True, ([1, 0, 0, 0, 0, 0, 0], (1, 1000), 0, (0, 1))),
      (To_Text ("s"), True, ([0, 0, 1, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("A"), True, ([0, 0, 0, 1, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("K"), True, ([0, 0, 0, 0, 1, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("mol"), True, ([0, 0, 0, 0, 0, 1, 0], (1, 1), 0, (0, 1))),
      (To_Text ("cd"), True, ([0, 0, 0, 0, 0, 0, 1], (1, 1), 0, (0, 1))),
      (To_Text ("rad"), True, ([0, 0, 0, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("sr"), True, ([0, 0, 0, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("Hz"), True, ([0, 0, -1, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("N"), True, ([1, 1, -2, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("Pa"), True, ([1, -1, -2, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("J"), True, ([1, 2, -2, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("W"), True, ([1, 2, -3, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("C"), True, ([0, 0, 1, 1, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("V"), True, ([1, 2, -3, -1, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("F"), True, ([-1, -2, 4, 2, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("ohm"), True, ([1, 2, -3, -2, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("S"), True, ([-1, -2, 3, 2, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("Wb"), True, ([1, 2, -2, -1, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("T"), True, ([1, 0, -2, -1, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("H"), True, ([1, 2, -2, -2, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("degC"),
       False,
       ([0, 0, 0, 0, 1, 0, 0], (1, 1), 0, (5463, 20))),
      (To_Text ("lm"), True, ([0, 0, 0, 0, 0, 0, 1], (1, 1), 0, (0, 1))),
      (To_Text ("lx"), True, ([0, -2, 0, 0, 0, 0, 1], (1, 1), 0, (0, 1))),
      (To_Text ("Bq"), True, ([0, 0, -1, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("Gy"), True, ([0, 2, -2, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("Sv"), True, ([0, 2, -2, 0, 0, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("kat"), True, ([0, 0, -1, 0, 0, 1, 0], (1, 1), 0, (0, 1))),
      (To_Text ("L"), True, ([0, 3, 0, 0, 0, 0, 0], (1, 1000), 0, (0, 1))),
      (To_Text ("l"), True, ([0, 3, 0, 0, 0, 0, 0], (1, 1000), 0, (0, 1))),
      (To_Text ("bar"),
       True,
       ([1, -1, -2, 0, 0, 0, 0], (100_000, 1), 0, (0, 1))),
      (To_Text ("min"), False, ([0, 0, 1, 0, 0, 0, 0], (60, 1), 0, (0, 1))),
      (To_Text ("h"), False, ([0, 0, 1, 0, 0, 0, 0], (3600, 1), 0, (0, 1))),
      (To_Text ("d"), False, ([0, 0, 1, 0, 0, 0, 0], (86400, 1), 0, (0, 1))),
      (To_Text ("deg"), False, ([0, 0, 0, 0, 0, 0, 0], (1, 180), 1, (0, 1))),
      (To_Text ("in"), False, ([0, 1, 0, 0, 0, 0, 0], (127, 5000), 0, (0, 1))),
      (To_Text ("ft"), False, ([0, 1, 0, 0, 0, 0, 0], (381, 1250), 0, (0, 1))),
      (To_Text ("mi"),
       False,
       ([0, 1, 0, 0, 0, 0, 0], (201_168, 125), 0, (0, 1))),
      (To_Text ("lb"),
       False,
       ([1, 0, 0, 0, 0, 0, 0], (45_359_237, 100_000_000), 0, (0, 1))),
      (To_Text ("lbm"),
       False,
       ([1, 0, 0, 0, 0, 0, 0], (45_359_237, 100_000_000), 0, (0, 1))),
      (To_Text ("lbf"),
       False,
       ([1, 1, -2, 0, 0, 0, 0],
        (8_896_443_230_521, 2_000_000_000_000),
        0,
        (0, 1))),
      (To_Text ("psi"),
       False,
       ([1, -1, -2, 0, 0, 0, 0],
        (8_896_443_230_521, 1_290_320_000),
        0,
        (0, 1))),
      (To_Text ("atm"),
       False,
       ([1, -1, -2, 0, 0, 0, 0], (101_325, 1), 0, (0, 1))),
      (To_Text ("torr"),
       False,
       ([1, -1, -2, 0, 0, 0, 0], (20265, 152), 0, (0, 1))),
      (To_Text ("Torr"),
       False,
       ([1, -1, -2, 0, 0, 0, 0], (20265, 152), 0, (0, 1))),
      (To_Text ("mmHg"),
       False,
       ([1, -1, -2, 0, 0, 0, 0], (26_664_477_483, 200_000_000), 0, (0, 1))),
      (To_Text ("BTU_IT"),
       False,
       ([1, 2, -2, 0, 0, 0, 0], (52_752_792_631, 50_000_000), 0, (0, 1))),
      (To_Text ("Btu"),
       False,
       ([1, 2, -2, 0, 0, 0, 0], (52_752_792_631, 50_000_000), 0, (0, 1))),
      (To_Text ("cal_IT"),
       False,
       ([1, 2, -2, 0, 0, 0, 0], (10467, 2500), 0, (0, 1))),
      (To_Text ("kWh"),
       False,
       ([1, 2, -2, 0, 0, 0, 0], (3_600_000, 1), 0, (0, 1))),
      (To_Text ("hp"),
       False,
       ([1, 2, -3, 0, 0, 0, 0],
        (37_284_993_579_113_511, 50_000_000_000_000),
        0,
        (0, 1))),
      (To_Text ("gal"),
       False,
       ([0, 3, 0, 0, 0, 0, 0], (473_176_473, 125_000_000_000), 0, (0, 1))),
      (To_Text ("degR"), False, ([0, 0, 0, 0, 1, 0, 0], (5, 9), 0, (0, 1))),
      (To_Text ("degF"),
       False,
       ([0, 0, 0, 0, 1, 0, 0], (5, 9), 0, (45967, 100))),
      (To_Text ("delta_degC"),
       False,
       ([0, 0, 0, 0, 1, 0, 0], (1, 1), 0, (0, 1))),
      (To_Text ("delta_degF"),
       False,
       ([0, 0, 0, 0, 1, 0, 0], (5, 9), 0, (0, 1)))];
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
end Ricemath_Units_Glue.Lookup;
