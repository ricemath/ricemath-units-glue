with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Units_Glue.Float_Ops
  with SPARK_Mode => Off
is
   use Interfaces;

   type Bits_64 is array (Pi_Exponent) of Unsigned_64;
   type Bits_32 is array (Pi_Exponent) of Unsigned_32;

   function To_Double is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   function To_Single is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   --  The bits of the generated table of src/generated/units.rs.
   Pi_64 : constant Bits_64 :=
     [16#3f1b_a0a1_2450_c6b4#,
      16#3f35_b2d4_873d_06a7#,
      16#3f51_0ac0_e0a9_d163#,
      16#3f6a_c4ff_3f4b_8c2a#,
      16#3f85_0654_d05c_8a40#,
      16#3fa0_8345_eb45_d77e#,
      16#3fb9_f02f_6222_c720#,
      16#3fd4_5f30_6dc9_c883#,
      16#3ff0_0000_0000_0000#,
      16#4009_21fb_5444_2d18#,
      16#4023_bd3c_c9be_45de#,
      16#403f_019b_5938_9d7c#,
      16#4058_5a2e_8c29_0826#,
      16#4073_2050_a0fe_5034#,
      16#408e_0b1d_1185_6df8#,
      16#40a7_9896_21f3_7f34#,
      16#40c2_8843_f855_a862#];

   Pi_32 : constant Bits_32 :=
     [16#38dd_0509#,
      16#39ad_96a4#,
      16#3a88_5607#,
      16#3b56_27fa#,
      16#3c28_32a7#,
      16#3d04_1a2f#,
      16#3dcf_817b#,
      16#3ea2_f983#,
      16#3f80_0000#,
      16#4049_0fdb#,
      16#411d_e9e6#,
      16#41f8_0cdb#,
      16#42c2_d174#,
      16#4399_0285#,
      16#4470_58e9#,
      16#453c_c4b1#,
      16#4614_4220#];

   function Epsilon return Real is
   begin
      return Real (if Mantissa_Digits = 24 then 2.0**(-23) else 2.0**(-52));
   end Epsilon;

   function Tiny return Real is
   begin
      return Real (if Mantissa_Digits = 24 then 2.0**(-126) else 2.0**(-1022));
   end Tiny;

   function From_Long (V : Long_Float) return Real is
   begin
      return Real (V);
   end From_Long;

   function To_Long (X : Real) return Long_Float is
   begin
      return Long_Float (X);
   end To_Long;

   function From_Mantissa (M : Long_Long_Unsigned) return Real is
   begin
      return Real (Long_Float (M));
   end From_Mantissa;

   function Abs_Of (X : Real) return Real is
   begin
      return abs X;
   end Abs_Of;

   function Ldexp (X : Real; E : Integer) return Real is
   begin
      if X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      --  Scaling in Long_Float is exact; the final conversion rounds once.
      return Real (Long_Float'Scaling (Long_Float (X), E));
   end Ldexp;

   function Is_Finite (X : Real) return Boolean is
   begin
      return X'Valid and then abs X <= Real'Last;
   end Is_Finite;

   function Pi_Power (K : Integer; Value : out Real) return Boolean is
   begin
      Value := 0.0;
      if K not in Pi_Exponent then
         return False;
      end if;
      Value :=
        (if Mantissa_Digits = 24
         then Real (To_Single (Pi_32 (K)))
         else Real (To_Double (Pi_64 (K))));
      return True;
   end Pi_Power;
end Ricemath_Units_Glue.Float_Ops;
