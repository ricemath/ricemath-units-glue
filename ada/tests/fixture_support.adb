with Ada.Characters.Handling;
with Ada.Exceptions;
with Ada.Numerics;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Support
  with SPARK_Mode => Off  --  Test parsing and float checks are outside SPARK.
is
   use Ada.Strings.Unbounded;
   use type Interfaces.Unsigned_64;
   function As_Real is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (S : String; Separator : Character := ASCII.HT) return Cells
   is
      C     : Cells;
      First : Positive := S'First;
      procedure Append (Last : Natural) is
      begin
         if C.Length = C.Data'Length then
            raise Fixture_Error with "too many fields";
         end if;
         C.Length := C.Length + 1;
         C.Data (C.Length) := To_Unbounded_String (S (First .. Last));
      end Append;
   begin
      for I in S'Range loop
         if S (I) = Separator then
            Append (I - 1);
            First := I + 1;
         end if;
      end loop;
      Append (S'Last);
      return C;
   end Split;

   function Field (C : Cells; Index : Positive) return String is
   begin
      if Index > C.Length then
         raise Fixture_Error with "missing field";
      end if;
      return To_String (C.Data (Index));
   end Field;

   function Column (C : Cells; Name : String) return Natural is
   begin
      for I in 1 .. C.Length loop
         if Field (C, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Number (S : String) return Optional_Number is
      Lower : constant String := Ada.Characters.Handling.To_Lower (S);
      Bits  : Interfaces.Unsigned_64 := 16#7FF0_0000_0000_0000#;
   begin
      if S = "-" then
         return (others => <>);
      elsif Lower = "nan" then
         Bits := 16#7FF8_0000_0000_0000#;
      elsif Lower = "-inf" or else Lower = "-infinity" then
         Bits := 16#FFF0_0000_0000_0000#;
      elsif Lower /= "inf"
        and then Lower /= "+inf"
        and then Lower /= "infinity"
        and then Lower /= "+infinity"
      then
         return (True, Long_Float'Value (S));
      end if;
      return (True, As_Real (Bits));
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & S;
   end Number;

   procedure Read
     (Path  : String;
      Visit : not null access procedure (C : Cells; Line : Positive))
   is
      F           : Ada.Text_IO.File_Type;
      Line, Width : Natural := 0;
      procedure Consume (Text : String) is
         Last : Natural := Text'Last;
      begin
         if Last >= Text'First and then Text (Last) = ASCII.CR then
            Last := Last - 1;
         end if;
         if Last >= Text'First and then Text (Text'First) = '#' then
            return;
         end if;
         declare
            C : constant Cells := Split (Text (Text'First .. Last));
         begin
            if Width = 0 then
               Width := C.Length;
               if Text (Text'First .. Last)
                 /= "function"
                    & ASCII.HT
                    & "args"
                    & ASCII.HT
                    & "error"
                    & ASCII.HT
                    & "value"
                    & ASCII.HT
                    & "x"
                 and then Text (Text'First .. Last)
                          /= "function"
                             & ASCII.HT
                             & "value"
                             & ASCII.HT
                             & "units"
                             & ASCII.HT
                             & "error"
                             & ASCII.HT
                             & "o"
                             & ASCII.HT
                             & "scale"
                             & ASCII.HT
                             & "k"
                             & ASCII.HT
                             & "x"
               then
                  raise Fixture_Error with "bad column header";
               end if;
            elsif C.Length /= Width then
               raise Fixture_Error with "wrong field count";
            else
               Visit (C, Line);
            end if;
         end;
      end Consume;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         Line := Line + 1;
         Consume (Ada.Text_IO.Get_Line (F));
      end loop;
      Ada.Text_IO.Close (F);
      if Width = 0 then
         raise Fixture_Error with "no column header";
      end if;
   exception
      when E : others =>
         if Ada.Text_IO.Is_Open (F) then
            Ada.Text_IO.Close (F);
         end if;
         raise Fixture_Error
           with
             Path
             & ": line"
             & Natural'Image (Line)
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Read;

   function Float_Matches
     (Got, Oracle, Scale, K : Long_Float;
      Single                : Boolean;
      X                     : Optional_Number := (others => <>)) return Boolean
   is
      Eps   : constant Long_Float :=
        (if Single then 2.0**(-23) else 2.0**(-52));
      Tiny  : constant Long_Float :=
        (if Single then 2.0**(-126) else 2.0**(-1022));
      Bound : constant Long_Float := K * (Eps * Scale + Tiny);
   begin
      return
        abs (Got - Oracle) <= Bound
        and then (not X.Present
                  or else abs (Got - X.Value)
                          <= Bound + abs (X.Value - Oracle));
   end Float_Matches;

   function Exact_Matches (Got, Expected : String) return Boolean is
   begin
      return Got = Expected;
   end Exact_Matches;

   procedure Check_Exact (C : Cells; Got : Result; R : in out Report) is
      X : constant Optional_Number := Number (Field (C, 5));
   begin
      if Got.Kind /= Exact_Value
        or else not Exact_Matches (To_String (Got.Text), Field (C, 4))
      then
         raise Fixture_Error with "exact result mismatch";
      end if;
      if X.Present then
         declare
            Parts  : constant Cells := Split (To_String (Got.Text), ';');
            Ratio  : constant Cells := Split (Field (Parts, 2), '/');
            N      : constant Long_Float := Number (Field (Ratio, 1)).Value;
            D      : constant Long_Float := Number (Field (Ratio, 2)).Value;
            Pi     : constant Long_Float := Ada.Numerics.Pi;
            Power  : constant Integer := Integer'Value (Field (Parts, 3));
            Factor : constant Long_Float := N / D * Pi**Power;
         begin
            if not (abs (Factor - X.Value) <= 8.0 * 2.0**(-52) * abs X.Value)
            then
               raise Fixture_Error with "exact factor outside X bound";
            end if;
         end;
      end if;
      if X.Present then
         R.X_Rows := R.X_Rows + 1;
      end if;
   end Check_Exact;

   procedure Check_Float
     (C : Cells; Got : Result; Single : Boolean; R : in out Report)
   is

      O     : constant Long_Float := Number (Field (C, 5)).Value;
      Scale : constant Long_Float := Number (Field (C, 6)).Value;
      K     : constant Long_Float := Number (Field (C, 7)).Value;
      Eps   : constant Long_Float :=
        (if Single then 2.0**(-23) else 2.0**(-52));
      Tiny  : constant Long_Float :=
        (if Single then 2.0**(-126) else 2.0**(-1022));
   begin
      if Got.Kind /= Float_Value then
         raise Fixture_Error with "expected float result";
      end if;
      if not Float_Matches
               (Got.Value, O, Scale, K, Single, Number (Field (C, 8)))
      then
         raise Fixture_Error with "float result outside bound";
      end if;
      R.Worst :=
        Long_Float'Max (R.Worst, abs (Got.Value - O) / (Eps * Scale + Tiny));
      if Number (Field (C, 8)).Present then
         R.X_Rows := R.X_Rows + 1;
      end if;
   end Check_Float;

   function Replay
     (Path, Name : String;
      Single     : Boolean;
      Call       :
        not null access function
          (Value : Optional_Number; Args : String) return Result) return Report
   is
      R : Report;
      procedure Visit (C : Cells; Line : Positive) is
         pragma Unreferenced (Line);
         Exact     : constant Boolean := C.Length = 5;
         Error_Col : constant Positive := (if Exact then 3 else 4);
         Args_Col  : constant Positive := (if Exact then 2 else 3);
         Input     : Optional_Number;
      begin
         if Field (C, 1) /= Name then
            return;
         end if;
         R.Rows := R.Rows + 1;
         if not Exact then
            Input := Number (Field (C, 2));
         end if;
         declare
            Got  : constant Result := Call (Input, Field (C, Args_Col));
            Want : constant String := Field (C, Error_Col);
         begin
            if Want /= "-" then
               R.Error_Rows := R.Error_Rows + 1;
               if Got.Kind /= Failure or else To_String (Got.Text) /= Want then
                  raise Fixture_Error with "error code mismatch";
               end if;
            elsif Got.Kind = Failure then
               raise Fixture_Error
                 with "unexpected error: " & To_String (Got.Text);
            elsif Exact then
               Check_Exact (C, Got, R);
            else
               Check_Float (C, Got, Single, R);
            end if;
         end;
      end Visit;
   begin
      Read (Path, Visit'Access);
      if R.Rows = 0 then
         raise Fixture_Error with "no rows for " & Name;
      end if;
      return R;
   end Replay;
end Fixture_Support;
