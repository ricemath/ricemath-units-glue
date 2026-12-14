package body Ricemath_Units_Glue
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      T : Text;
   begin
      T.Length := S'Length;
      T.Data (1 .. S'Length) := S;
      return T;
   end To_Text;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Image;

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => To_Text (Name),
         Reason => To_Text (Reason));
   end Invalid;

   function Too_Large return Error is
   begin
      return
        (Kind            => No_Value,
         No_Value_Reason =>
           To_Text ("an exact result does not fit in its integer type"));
   end Too_Large;

   function Not_Finite return Error is
   begin
      return
        (Kind            => No_Value,
         No_Value_Reason =>
           To_Text ("the result is not a finite normal value of the type"));
   end Not_Finite;

   function Number (N : Integer) return String
   with SPARK_Mode => Off  --  Integer'Image is outside SPARK.
   is
      Img : constant String := Integer'Image (N);
   begin
      return (if N < 0 then Img else Img (Img'First + 1 .. Img'Last));
   end Number;

   function Exponents (D : Dimension) return String
   with SPARK_Mode => Off  --  Built from Number.
   is
      Result : String (1 .. 256);
      Last   : Natural := 0;

      procedure Put (S : String) is
      begin
         Result (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Put;
   begin
      Put ("[");
      for I in D'Range loop
         if I > D'First then
            Put (", ");
         end if;
         Put (Number (D (I)));
      end loop;
      Put ("]");
      return Result (1 .. Last);
   end Exponents;

   function Message (E : Error) return String
   with SPARK_Mode => Off  --  String concatenation is outside SPARK.
   is
   begin
      case E.Kind is
         when Ok                 =>
            return "";

         when Invalid_Input      =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when Syntax             =>
            return
              "syntax error at byte "
              & Number (E.Syntax_Position)
              & ": "
              & Image (E.Syntax_Reason);

         when Unknown_Unit       =>
            return "unknown unit at byte " & Number (E.Position);

         when Prefix_Not_Allowed =>
            return
              "the unit at byte " & Number (E.Position) & " takes no prefix";

         when Affine_In_Compound =>
            return
              "the affine unit at byte "
              & Number (E.Position)
              & " is in a compound expression (use delta_degC or delta_degF)";

         when Dimension_Mismatch =>
            return
              "dimension mismatch: "
              & Exponents (E.From)
              & " and "
              & Exponents (E.To);

         when No_Value           =>
            return "no value: " & Image (E.No_Value_Reason);
      end case;
   end Message;

end Ricemath_Units_Glue;
