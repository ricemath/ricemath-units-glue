--  Test code: the comparison rules of the Rust replay (tests/common/mod.rs).

package Replay is
   --  Bound of a float row: k * (eps * scale + tiny). eps and tiny are those of the type.
   function Bound (Eps, Tiny, Scale, K : Long_Float) return Long_Float
   is (K * (Eps * Scale + Tiny));

   --  |Y - Want| <= Bound; False if any value is NaN.
   function Within (Y, Want, Bound : Long_Float) return Boolean
   is (abs (Y - Want) <= Bound);

   --  Route O of one fixture row, and route X when the X text is not "-".
   --  Row layout of values.tsv: function value units error o scale k x.
   function Row_Ok (Row : String; Y, Eps, Tiny : Long_Float) return Boolean;
end Replay;
