with Ada.Numerics.Long_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Ricemath_Units_Glue.Convert;
with Ricemath_Units_Glue.Float_Ops;
with Ricemath_Units_Glue.Lookup;

package body Ricemath_Units_Glue.Bulk is
   use type Row_Number;
   package C is new Ricemath_Units_Glue.Convert (A);
   package F is new Ricemath_Units_Glue.Float_Ops (Real);
   package L is new Ricemath_Units_Glue.Lookup (A);
   function Cast is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Single is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function Nan return Real
   is (if Real'Machine_Mantissa = 24
       then Real (Single (16#7fc0_0000#))
       else Real (Cast (16#7ff8_0000_0000_0000#)));
   function Bulk_Find (Name : String) return Integer
   is (if Name = "convert"
       then 0
       elsif Name = "convert" & "_u"
       then 1
       elsif Name = "factor_value"
       then 2
       else -1);
   function Bulk_Shape (Id : Integer) return Integer
   is (case Id is
         when 0      => 259,
         when 1      => 516,
         when 2      => 257,
         when others => -1);
   function Saturating_Add (Left, Right : Row_Number) return Row_Number
   is (if Right > Row_Number'Last - Left
       then Row_Number'Last
       else Left + Right);
   function Histogram_Bin (S : Statistics; Value : Long_Float) return Positive
   is
      Low  : Natural := 0;
      High : Natural := S.Hist_Bins - 1;
      Mid  : Natural;
   begin
      while Low < High loop
         Mid := Low + (High - Low + 1) / 2;
         if S.Hist_Low
           + (S.Hist_High - S.Hist_Low)
             * Long_Float (Mid)
             / Long_Float (S.Hist_Bins)
           <= Value
         then
            Low := Mid;
         else
            High := Mid - 1;
         end if;
      end loop;
      return Low + 1;
   end Histogram_Bin;
   procedure Summary_Init (S : out Summary) is
   begin
      S := (others => <>);
   end Summary_Init;
   function Summary_Count (S : Summary) return Row_Number
   is (S.Count);
   function Summary_Failed (S : Summary) return Row_Number
   is (S.Failed);
   procedure Summary_Mean
     (S : Summary; Value : out Long_Float; Status : out Error) is
   begin
      Value := S.Mean;
      Status := (if S.Count = 0 then Not_Finite else (Kind => Ok));
   end Summary_Mean;
   procedure Summary_Std_Dev
     (S : Summary; Value : out Long_Float; Status : out Error) is
   begin
      Value := 0.0;
      Status := Not_Finite;
      if S.Count >= 2 then
         Value :=
           Ada.Numerics.Long_Elementary_Functions.Sqrt
             (Long_Float'Max (S.M2 / Long_Float (S.Count - 1), 0.0));
         Status := (Kind => Ok);
      end if;
   end Summary_Std_Dev;
   procedure Summary_Min
     (S      : Summary;
      Row    : out Row_Number;
      Value  : out Long_Float;
      Status : out Error) is
   begin
      Row := S.Min_Row;
      Value := S.Minimum;
      Status := (if S.Count = 0 then Not_Finite else (Kind => Ok));
   end Summary_Min;
   procedure Summary_Max
     (S      : Summary;
      Row    : out Row_Number;
      Value  : out Long_Float;
      Status : out Error) is
   begin
      Row := S.Max_Row;
      Value := S.Maximum;
      Status := (if S.Count = 0 then Not_Finite else (Kind => Ok));
   end Summary_Max;
   procedure Record_Value
     (S : in out Summary; Row : Row_Number; X : Real; Good : Boolean)
   is
      Delta_Mean : Long_Float;
      V          : constant Long_Float := Long_Float (X);
   begin
      if not Good or else not F.Is_Finite (X) then
         S.Failed := Saturating_Add (S.Failed, 1);
         return;
      end if;
      S.Count := Saturating_Add (S.Count, 1);
      Delta_Mean := V - S.Mean;
      S.Mean := S.Mean + Delta_Mean / Long_Float (S.Count);
      S.M2 := S.M2 + Delta_Mean * (V - S.Mean);
      if S.Count = 1 or else V < S.Minimum then
         S.Minimum := V;
         S.Min_Row := Row;
      end if;
      if S.Count = 1 or else V > S.Maximum then
         S.Maximum := V;
         S.Max_Row := Row;
      end if;
   end Record_Value;
   procedure Summary_Merge (Into : in out Summary; Other : Summary) is
      N : constant Row_Number := Saturating_Add (Into.Count, Other.Count);
      D : constant Long_Float := Other.Mean - Into.Mean;
   begin
      Into.Failed := Saturating_Add (Into.Failed, Other.Failed);
      if Other.Count = 0 then
         return;
      elsif Into.Count = 0 then
         declare
            Failed : constant Row_Number := Into.Failed;
         begin
            Into := Other;
            Into.Failed := Failed;
         end;
         return;
      end if;
      Into.Mean := Into.Mean + D * (Long_Float (Other.Count) / Long_Float (N));
      Into.M2 :=
        Into.M2
        + (Other.M2
           + D
             * D
             * (Long_Float (Into.Count)
                * Long_Float (Other.Count)
                / Long_Float (N)));
      Into.Count := N;
      if Other.Minimum < Into.Minimum
        or else (Other.Minimum = Into.Minimum and Other.Min_Row < Into.Min_Row)
      then
         Into.Minimum := Other.Minimum;
         Into.Min_Row := Other.Min_Row;
      end if;
      if Other.Maximum > Into.Maximum
        or else (Other.Maximum = Into.Maximum and Other.Max_Row < Into.Max_Row)
      then
         Into.Maximum := Other.Maximum;
         Into.Max_Row := Other.Max_Row;
      end if;
   end Summary_Merge;
   function Valid_Stats
     (S : Statistics; Rows : Natural; First : Row_Number) return Boolean is
   begin
      for T of S.Thresholds loop
         if not T.Value'Valid or else abs T.Value > Long_Float'Last then
            return False;
         end if;
      end loop;
      if S.Hist_Bins > 0
        and then (not S.Hist_Low'Valid
                  or else not S.Hist_High'Valid
                  or else abs S.Hist_Low > Long_Float'Last
                  or else abs S.Hist_High > Long_Float'Last
                  or else S.Hist_High <= S.Hist_Low
                  or else S.Hist_High - S.Hist_Low > Long_Float'Last)
      then
         return False;
      end if;
      if S.Group_Count > 0 then
         if S.Group_Ids = null
           or else First > Row_Number (Natural'Last)
           or else First + Row_Number (Rows) > Row_Number (S.Group_Ids'Length)
         then
            return False;
         end if;
         for I in 1 .. Rows loop
            declare
               G : constant Integer :=
                 S.Group_Ids (S.Group_Ids'First + Natural (First) + I - 1);
            begin
               if G < 0 or else G >= S.Group_Count then
                  return False;
               end if;
            end;
         end loop;
      end if;
      return True;
   end Valid_Stats;
   procedure Record_Stats
     (S : in out Statistics; Row : Row_Number; X : Real; Good : Boolean)
   is
      V   : constant Long_Float := Long_Float (X);
      Bin : Positive;
   begin
      Record_Value (S.Total, Row, X, Good);
      if S.Group_Count > 0 then
         Record_Value
           (S.Groups (S.Group_Ids (S.Group_Ids'First + Natural (Row)) + 1),
            Row,
            X,
            Good);
      end if;
      if not Good or else not F.Is_Finite (X) then
         return;
      end if;
      for T of S.Thresholds loop
         if V < T.Value then
            T.Below := Saturating_Add (T.Below, 1);
         else
            T.At_Or_Above := Saturating_Add (T.At_Or_Above, 1);
         end if;
      end loop;
      if S.Hist_Bins > 0 then
         if V < S.Hist_Low then
            S.Hist_Below := Saturating_Add (S.Hist_Below, 1);
         elsif V >= S.Hist_High then
            S.Hist_Above := Saturating_Add (S.Hist_Above, 1);
         else
            Bin := Histogram_Bin (S, V);
            S.Histogram (Bin) := Saturating_Add (S.Histogram (Bin), 1);
         end if;
      end if;
   end Record_Stats;
   procedure Stats_Merge
     (Into : in out Statistics; Other : Statistics; Status : out Integer) is
   begin
      Status := -7;
      if Into.Limit_Count /= Other.Limit_Count
        or Into.Hist_Bins /= Other.Hist_Bins
        or Into.Group_Count /= Other.Group_Count
        or (Into.Hist_Bins > 0
            and then (Into.Hist_Low /= Other.Hist_Low
                      or Into.Hist_High /= Other.Hist_High))
      then
         return;
      end if;
      for I in Into.Thresholds'Range loop
         if Into.Thresholds (I).Value /= Other.Thresholds (I).Value then
            return;
         end if;
      end loop;
      Summary_Merge (Into.Total, Other.Total);
      for I in Into.Thresholds'Range loop
         Into.Thresholds (I).Below :=
           Saturating_Add
             (Into.Thresholds (I).Below, Other.Thresholds (I).Below);
         Into.Thresholds (I).At_Or_Above :=
           Saturating_Add
             (Into.Thresholds (I).At_Or_Above,
              Other.Thresholds (I).At_Or_Above);
      end loop;
      for I in Into.Histogram'Range loop
         Into.Histogram (I) :=
           Saturating_Add (Into.Histogram (I), Other.Histogram (I));
      end loop;
      Into.Hist_Below := Saturating_Add (Into.Hist_Below, Other.Hist_Below);
      Into.Hist_Above := Saturating_Add (Into.Hist_Above, Other.Hist_Above);
      for I in Into.Groups'Range loop
         Summary_Merge (Into.Groups (I), Other.Groups (I));
      end loop;
      Status := 0;
   end Stats_Merge;
   function Unit_Index (X : Real) return Natural is
   begin
      for I in L.Units'Range loop
         if X = Real (I - L.Units'First) then
            return I;
         end if;
      end loop;
      return 0;
   end Unit_Index;
   procedure Run_Row
     (Id : Integer; X : Values; Y : out Values; Code : out Integer)
   is
      From, Target : Natural;
      E            : Error;
      M            : Measured;
   begin
      Y := [others => Nan];
      Code := 1;
      if Id /= 2 and then not F.Is_Finite (X (0)) then
         return;
      end if;
      if Id = 1 and then (not F.Is_Finite (X (1)) or else X (1) < 0.0) then
         return;
      end if;
      Code := 4;
      From := Unit_Index (X (if Id = 2 then 0 elsif Id = 1 then 2 else 1));
      if From = 0 then
         return;
      end if;
      if Id = 2 then
         Factor_Value (L.Units (From).Value, Y (0), E);
      else
         Target := Unit_Index (X (if Id = 1 then 3 else 2));
         if Target = 0 then
            return;
         end if;
         if Id = 1 then
            C.Convert
              (Measured'(X (0), X (1)),
               L.Units (From).Value,
               L.Units (Target).Value,
               M,
               E);
            if E.Kind = Ok then
               Y := [M.Value, M.Std_Dev];
            end if;
         else
            C.Convert
              (X (0), L.Units (From).Value, L.Units (Target).Value, Y (0), E);
         end if;
      end if;
      Code :=
        (case E.Kind is
           when Ok                 => 0,
           when Invalid_Input      => 1,
           when Dimension_Mismatch => 2,
           when No_Value           => 3,
           when others             => 5);
      if Code /= 0 then
         Y := [others => Nan];
      end if;
   end Run_Row;
   procedure Validate_Call
     (Id              : Integer;
      Rows            : Natural;
      Inputs, Outputs : Columns;
      Row_Status      : Codes_Access;
      First_Row       : Row_Number;
      Stats           : Statistics_Columns;
      Status          : out Integer)
   is
      Shape : constant Integer := Bulk_Shape (Id);
   begin
      Status := -1;
      if Shape < 0 then
         return;
      end if;
      Status := -2;
      if Inputs'Length /= Shape mod 256 then
         return;
      end if;
      Status := -3;
      if Outputs'Length /= Shape / 256 or Stats'Length /= Shape / 256 then
         return;
      end if;
      for Col of Inputs loop
         Status := -5;
         if Col = null then
            return;
         end if;
         Status := -4;
         if Col'Length /= 1 and Col'Length /= Rows then
            return;
         end if;
      end loop;
      Status := -4;
      for Col of Outputs loop
         if Col /= null and then Col'Length /= Rows then
            return;
         end if;
      end loop;
      if (Row_Status /= null and then Row_Status'Length /= Rows)
        or else First_Row > Row_Number'Last - Row_Number (Rows)
      then
         return;
      end if;
      Status := -7;
      for S of Stats loop
         if S /= null and then not Valid_Stats (S.all, Rows, First_Row) then
            return;
         end if;
      end loop;
      Status := 0;
   end Validate_Call;
   procedure Call_Batch_Stats
     (Id              : Integer;
      Rows            : Natural;
      Inputs, Outputs : Columns;
      Row_Status      : Codes_Access;
      First_Row       : Row_Number;
      Stats           : Statistics_Columns;
      Status          : out Integer)
   is
      X    : Values (0 .. 3) := [others => 0.0];
      Y    : Values (0 .. 1);
      Code : Integer;
   begin
      Validate_Call
        (Id, Rows, Inputs, Outputs, Row_Status, First_Row, Stats, Status);
      if Status /= 0 then
         return;
      end if;
      for I in 1 .. Rows loop
         for J in Inputs'Range loop
            X (J - Inputs'First) :=
              Inputs (J)
                (Inputs (J)'First
                 + (if Inputs (J)'Length = 1 then 0 else I - 1));
         end loop;
         Run_Row (Id, X, Y, Code);
         for J in Outputs'Range loop
            if Outputs (J) /= null then
               Outputs (J) (Outputs (J)'First + I - 1) :=
                 Y (J - Outputs'First);
            end if;
         end loop;
         if Row_Status /= null then
            Row_Status (Row_Status'First + I - 1) := Code;
         end if;
         for J in Stats'Range loop
            if Stats (J) /= null then
               Record_Stats
                 (Stats (J).all,
                  First_Row + Row_Number (I - 1),
                  Y (J - Stats'First),
                  Code = 0);
            end if;
         end loop;
      end loop;
      Status := 0;
   end Call_Batch_Stats;
   procedure Call_Batch
     (Id              : Integer;
      Rows            : Natural;
      Inputs, Outputs : Columns;
      Row_Status      : Codes_Access;
      Status          : out Integer)
   is
      Stats : constant Statistics_Columns (Outputs'Range) := [others => null];
   begin
      Call_Batch_Stats
        (Id, Rows, Inputs, Outputs, Row_Status, 0, Stats, Status);
   end Call_Batch;
end Ricemath_Units_Glue.Bulk;
