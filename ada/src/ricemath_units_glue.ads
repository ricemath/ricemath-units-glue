--  Ricemath_Units_Glue: the error values and the public constants of the crate.
--  An error is a value, not an exception. The texts equal the Rust Display texts.

package Ricemath_Units_Glue
  with SPARK_Mode => On, Pure
is
   Version : constant String := "0.1.1";

   --  Same value as MAX_PI_POWER, MAX_UNIT_PI and BASE_COUNT of src/.
   Max_Pi_Power : constant := 8;
   Max_Unit_Pi  : constant := 4;
   Base_Count   : constant := 7;

   Max_Text : constant := 128;
   subtype Text_Length is Natural range 0 .. Max_Text;

   --  A short text of fixed capacity: no allocation.
   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;
   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   --  One exponent for each base unit, in the order of BASE_UNITS: kg m s A K mol cd.
   type Dimension is array (1 .. Base_Count) of Integer;

   Dimensionless      : constant Dimension := [0, 0, 0, 0, 0, 0, 0];
   Mass               : constant Dimension := [1, 0, 0, 0, 0, 0, 0];
   Length             : constant Dimension := [0, 1, 0, 0, 0, 0, 0];
   Time               : constant Dimension := [0, 0, 1, 0, 0, 0, 0];
   Current            : constant Dimension := [0, 0, 0, 1, 0, 0, 0];
   Temperature        : constant Dimension := [0, 0, 0, 0, 1, 0, 0];
   Amount             : constant Dimension := [0, 0, 0, 0, 0, 1, 0];
   Luminous_Intensity : constant Dimension := [0, 0, 0, 0, 0, 0, 1];
   Area               : constant Dimension := [0, 2, 0, 0, 0, 0, 0];
   Volume             : constant Dimension := [0, 3, 0, 0, 0, 0, 0];
   Speed              : constant Dimension := [0, 1, -1, 0, 0, 0, 0];
   Force              : constant Dimension := [1, 1, -2, 0, 0, 0, 0];
   Pressure           : constant Dimension := [1, -1, -2, 0, 0, 0, 0];
   Energy             : constant Dimension := [1, 2, -2, 0, 0, 0, 0];
   Power              : constant Dimension := [1, 2, -3, 0, 0, 0, 0];

   type Unit_Kind is
     (Si_Base, Si_Derived, Si_Accepted, Customary, Temperature_Kind);
   type Role is (Input, Output);

   type Status_Kind is
     (Ok,
      Invalid_Input,
      Syntax,
      Unknown_Unit,
      Prefix_Not_Allowed,
      Affine_In_Compound,
      Dimension_Mismatch,
      No_Value);

   --  The Rust Error enum: one variant for each status kind except Ok.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Syntax =>
            Syntax_Position : Natural;
            Syntax_Reason   : Text;

         when Unknown_Unit | Prefix_Not_Allowed | Affine_In_Compound =>
            Position : Natural;

         when Dimension_Mismatch =>
            From, To : Dimension;

         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   --  The Rust Display text of an error. An Ok value gives the empty text.
   function Message (E : Error) return String
   with SPARK_Mode => Off;  --  String concatenation is outside SPARK.

   --  A Rust constructor: crate::error::invalid, too_large, not_finite.
   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function Too_Large return Error;
   function Not_Finite return Error;

end Ricemath_Units_Glue;
