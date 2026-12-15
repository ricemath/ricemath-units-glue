with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Lookup;
with Ricemath_Units_Glue.Convert, Ricemath_Units_Glue.Parse;
with Ricemath_Units_Glue.Format, Ricemath_Units_Glue.Signature;
procedure Units_Glue_Example is
   package A is new Ricemath_Units_Glue.Algebra (Long_Float);
   use type A.Int128;
   package L is new Ricemath_Units_Glue.Lookup (A);
   package C is new Ricemath_Units_Glue.Convert (A);
   package P is new Ricemath_Units_Glue.Parse (A);
   package F is new Ricemath_Units_Glue.Format (A);
   package S is new Ricemath_Units_Glue.Signature (A);
   U, V, W : A.Unit;
   E : Error;
   R : A.Rational;
   Map : A.Conversion_Map;
   Y : Long_Float;
   Buf : String (1 .. 64);
   Last, First : Natural;
   procedure Check is
   begin
      if E.Kind /= Ok then
         raise Program_Error with Message (E);
      end if;
   end Check;
begin
   L.Find_Unit ("ft", U, E); Check;
   L.Find_Unit ("m", V, E); Check;
   C.Convert_Exact ((1, 1), U, V, R, E); Check;
   Put_Line ("Foot in metres:" & R.Num'Image & "/" & R.Den'Image);
   P.Convert_Text (32.0, "degF", "degC", Y, E); Check;
   Put_Line ("Freezing is zero Celsius: " & Boolean'Image (Y = 0.0));
   P.Parse_Unit ("kg*m/s^2", W, E); Check;
   F.Format_Base (W.Dims, Buf, Last, E); Check;
   Put_Line ("Force: " & Buf (1 .. Last));
   S.Arguments ("ricemath-psychro", "calc_from_rel_hum", "si", First, Last, E); Check;
   S.Check_Argument (S.Data.Table (First), S.Data.Table (First).Value, Map, E); Check;
   Put_Line ("Argument map is identity: " & Boolean'Image (Map.Ratio.Num = Map.Ratio.Den));
   C.Convert (1.0, U, W, Y, E);
   Put_Line ("Error: " & Status_Kind'Image (E.Kind));
end Units_Glue_Example;
