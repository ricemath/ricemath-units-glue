with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra;
with Ricemath_Units_Glue.Bulk;
with Ricemath_Units_Glue.Whole_Task;
package body Test_Bulk is
   function Pin (Name : String) return String is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "tests/data/plain_api.tsv");
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Fixture_Reader.Field (Line, 1) = Name then
               Ada.Text_IO.Close (F);
               return Fixture_Reader.Field (Line, 2);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (False, "absent pin " & Name);
      return "";
   end Pin;
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Replay_Only : Boolean);
   end Checks;
   package body Checks is
      package A is new Ricemath_Units_Glue.Algebra (Real);
      package B is new Ricemath_Units_Glue.Bulk (A); use B;
      package W is new Ricemath_Units_Glue.Whole_Task (A);
      use type Interfaces.Unsigned_64;
      use type W.Values;
      function Cast is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      function Numbers (S : String; Last : Boolean := False) return Values is
         Start : Positive := Ada.Strings.Fixed.Index
           (S, "[", Going => (if Last then Ada.Strings.Backward else Ada.Strings.Forward)) + 1;
         Stop : Natural;
         Result : Values (0 .. 2);
      begin
         for I in Result'Range loop
            Stop := Start;
            while S (Stop) not in ',' | ']' loop Stop := Stop + 1; end loop;
            Result (I) := Real (Fixture_Reader.To_Number
              (Ada.Strings.Fixed.Trim (S (Start .. Stop - 1), Ada.Strings.Both)));
            Start := Stop + 1;
         end loop;
         return Result;
      end Numbers;
      procedure Run (Replay_Only : Boolean) is
         Input : aliased Values := [310.7, -45.3, 0.77];
         From : aliased Values := [1.0, 2.0, 3.0];
         Target : aliased Values := [2.0, 1.0, 3.0];
         Output : aliased Values := [-99.0, -99.0, -99.0];
         Codes_Out : aliased Codes := [-99, -99, -99];
         S, Other : aliased Statistics (1, 2, 2);
         Ids : aliased Codes := [0, 1, 0];
         Status : Integer;
         E : Error;
         V, Mean, M2 : Long_Float;
         Row : Row_Number;
         Empty : Summary;
         Want : constant Values := Numbers (Pin ("bulk_run64()"));
         WT : constant Values := Numbers (Pin ("table_run()"), Last => True);
         Table_Output : W.Values (4 .. 6) := [others => -99.0];
         Table_Errors : W.Errors (2 .. 4);
         TS : W.Table_Summary;
         Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
         procedure Near (Got, Expected : Long_Float) is
         begin
            Assert (abs (Got - Expected) <= 16.0 * Eps * Long_Float'Max (1.0, abs Expected),
                    "got" & Got'Image & " expected" & Expected'Image);
         end Near;
      begin
         if Replay_Only then
            --  Given pinned Rust rows, when called in Ada, then results replay in both precisions.
            Assert (Bulk_Find ("convert") = 0 and Bulk_Find ("convert_u") = 1
                    and Bulk_Find ("factor_value") = 2, "bulk names");
            Assert (Bulk_Shape (0) = 259 and Bulk_Shape (1) = 516
                    and Bulk_Shape (2) = 257, "bulk shapes");
            Assert (Ada.Strings.Fixed.Index (Pin ("BULK_FUNCTIONS"), "convert_u") > 0,
                    "replay bulk metadata");
            Call_Batch (0, 3, [Input'Unchecked_Access, From'Unchecked_Access,
                        Target'Unchecked_Access], [Output'Unchecked_Access],
                        Codes_Out'Unchecked_Access, Status);
            Assert (Status = 0 and Codes_Out = Codes'[0, 0, 0], "bulk replay status");
            for I in Want'Range loop Near (Long_Float (Output (I)), Long_Float (Want (I))); end loop;
            S.Thresholds (1).Value := Long_Float (Want (1));
            S.Hist_Low := -1.0;
            S.Hist_High := 1.0;
            S.Group_Ids := Ids'Unchecked_Access;
            Call_Batch_Stats (0, 3, [Input'Unchecked_Access, From'Unchecked_Access,
                              Target'Unchecked_Access], [Output'Unchecked_Access],
                              Codes_Out'Unchecked_Access, 0, [S'Unchecked_Access], Status);
            Assert (Status = 0 and Summary_Count (S.Total) = 3
                    and Summary_Failed (S.Total) = 0, "statistics counts");
            Mean := 0.0;
            M2 := 0.0;
            for X of Want loop Mean := Mean + Long_Float (X) / 3.0; end loop;
            for X of Want loop M2 := M2 + (Long_Float (X) - Mean) ** 2; end loop;
            Summary_Mean (S.Total, V, E); Assert (E.Kind = Ok, "mean"); Near (V, Mean);
            Summary_Std_Dev (S.Total, V, E); Assert (E.Kind = Ok, "deviation");
            Near (V, Ada.Numerics.Long_Elementary_Functions.Sqrt (M2 / 2.0));
            Summary_Min (S.Total, Row, V, E);
            Assert (E.Kind = Ok and Row = 1, "min row"); Near (V, Long_Float (Want (1)));
            Summary_Max (S.Total, Row, V, E);
            Assert (E.Kind = Ok and Row = 0, "max row"); Near (V, Long_Float (Want (0)));
            W.Convert_Table ([310.7, -45.3, 0.77],
              [To_Text ("ft"), To_Text ("nope"), To_Text ("in")], "m",
              Table_Output, Table_Errors, TS, E);
            Assert (E.Kind = Ok and TS.Converted = 2 and TS.Failed = 1
                    and TS.Has_First_Failed and TS.First_Failed = 1 and TS.Dims = Length,
                    "table replay summary");
            for I in WT'Range loop
               if I /= 1 then Near (Long_Float (Table_Output (I + 4)), Long_Float (WT (I))); end if;
            end loop;
            Assert (Table_Errors (2).Kind = Ok and Table_Errors (3).Kind = Unknown_Unit
                    and Table_Errors (4).Kind = Ok, "table replay errors");
            --  Given the stats pin, when factor_value runs, then both result rows equal the pin.
            declare
               Units : aliased Values := [0.0, 1.0];
               Out_Stats : aliased Values := [0.0, 0.0];
            begin
               Call_Batch_Stats (2, 2, [Units'Unchecked_Access], [Out_Stats'Unchecked_Access],
                                 null, 0, [null], Status);
               Assert (Status = 0 and Out_Stats = Values'[1.0, 1.0]
                       and Ada.Strings.Fixed.Index (Pin ("stats_run()"), "[1.0, 1.0]") > 0,
                       "stats replay");
            end;
            return;
         end if;
         --  Given bad shapes, when validated, then the call fails before any output changes.
         Call_Batch (99, 3, [], [Output'Unchecked_Access], null, Status);
         Assert (Status = -1 and Output = Values'[-99.0, -99.0, -99.0], "unknown id atomic");
         Assert (Bulk_Find ("bad") = -1 and Bulk_Shape (-1) = -1, "unknown lookup");
         Call_Batch (0, 3, [], [Output'Unchecked_Access], null, Status);
         Assert (Status = -2, "input count");
         Call_Batch (2, 3, [Input'Unchecked_Access], [], null, Status);
         Assert (Status = -3, "output count");
         Call_Batch (2, 2, [Input'Unchecked_Access], [Output'Unchecked_Access], null, Status);
         Assert (Status = -4, "input length");
         Call_Batch (2, 3, [null], [Output'Unchecked_Access], null, Status);
         Assert (Status = -5, "null input");
         Summary_Init (Empty);
         Assert (Summary_Count (Empty) = 0 and Summary_Failed (Empty) = 0, "empty counts");
         Summary_Mean (Empty, V, E); Assert (E.Kind = No_Value, "empty mean");
         Summary_Std_Dev (Empty, V, E); Assert (E.Kind = No_Value, "empty std dev");
         Summary_Min (Empty, Row, V, E); Assert (E.Kind = No_Value, "empty min");
         Summary_Max (Empty, Row, V, E); Assert (E.Kind = No_Value, "empty max");
         --  Given bad unit ids, when streamed, then rows fail and statistics exclude them.
         Input := [-1.0, 0.5, Real (Cast (16#7ff8_0000_0000_0000#))];
         S.Group_Ids := Ids'Unchecked_Access;
         S.Hist_Low := 0.0; S.Hist_High := 2.0;
         Call_Batch_Stats (2, 3, [Input'Unchecked_Access], [Output'Unchecked_Access],
                           Codes_Out'Unchecked_Access, 0, [S'Unchecked_Access], Status);
         Assert (Status = 0 and Codes_Out = Codes'[4, 4, 4]
                 and Summary_Count (S.Total) = 0 and Summary_Failed (S.Total) = 3,
                 "failed statistics");
         Input := [0.0, 1.0, 0.0];
         --  Given chunks and groups, when accumulated and merged, then counts and rows persist.
         Call_Batch_Stats (2, 3, [Input'Unchecked_Access], [null], null, 0,
                           [S'Unchecked_Access], Status);
         Assert (Status = 0 and Summary_Count (S.Total) = 3
                 and S.Histogram = Counts'[0, 3] and S.Thresholds (1).At_Or_Above = 3
                 and Summary_Count (S.Groups (1)) = 2, "histogram limits groups");
         Other.Group_Ids := Ids'Unchecked_Access;
         Other.Hist_Low := 0.0; Other.Hist_High := 2.0;
         Call_Batch_Stats (2, 3, [Input'Unchecked_Access], [null], null, 0,
                           [Other'Unchecked_Access], Status);
         Stats_Merge (S, Other, Status);
         Assert (Status = 0 and Summary_Count (S.Total) = 6
                 and Summary_Failed (S.Total) = 3 and S.Histogram = Counts'[0, 6], "merge");
         Summary_Merge (Empty, S.Total);
         Summary_Merge (Empty, Other.Total);
         Assert (Summary_Count (Empty) = 9 and Summary_Failed (Empty) = 3, "summary merge");
         Summary_Mean (Empty, V, E); Near (V, 1.0);
         Summary_Std_Dev (Empty, V, E); Near (V, 0.0);
         Other.Thresholds (1).Value := 9.0;
         Stats_Merge (S, Other, Status);
         Assert (Status = -7 and Summary_Count (S.Total) = 6, "merge mismatch atomic");
         Ids (2) := 2;
         Call_Batch_Stats (2, 3, [Input'Unchecked_Access], [Output'Unchecked_Access],
                           Codes_Out'Unchecked_Access, 0, [S'Unchecked_Access], Status);
         Assert (Status = -7 and Summary_Count (S.Total) = 6, "invalid group atomic");
         Ids (2) := 0;
         Call_Batch_Stats (2, 3, [Input'Unchecked_Access], [null], null, Row_Number'Last,
                           [S'Unchecked_Access], Status);
         Assert (Status = -4, "row overflow");
         --  Given a broadcast unit, when measured conversion runs, then scalar bits are retained.
         declare
            X : aliased Values := [2.0];
            D : aliased Values := [0.5];
            U : aliased Values := [0.0];
            Y, DY : aliased Values := [0.0, 0.0, 0.0];
         begin
            Call_Batch (1, 3, [X'Unchecked_Access, D'Unchecked_Access,
                        U'Unchecked_Access, U'Unchecked_Access],
                        [Y'Unchecked_Access, DY'Unchecked_Access], null, Status);
            Assert (Status = 0 and Y = Values'[2.0, 2.0, 2.0]
                    and DY = Values'[0.5, 0.5, 0.5], "measured broadcast");
            D (0) := -1.0;
            Call_Batch (1, 3, [X'Unchecked_Access, D'Unchecked_Access,
                        U'Unchecked_Access, U'Unchecked_Access],
                        [Y'Unchecked_Access, DY'Unchecked_Access], Codes_Out'Unchecked_Access, Status);
            Assert (Status = 0 and Codes_Out = Codes'[1, 1, 1], "bad deviation");
         end;
         --  Given split rows, when streamed or merged, then moments and absolute rows match.
         declare
            X : aliased Values := [2.0, 4.0, 6.0];
            U : aliased Values := [0.0];
            Head : aliased Values := [2.0];
            Tail : aliased Values := [4.0, 6.0];
            All_Rows, Chunks, Part, Join : aliased Statistics (0, 0, 0);
            Full_Mean, Full_Dev : Long_Float;
         begin
            Call_Batch_Stats (0, 3, [X'Unchecked_Access, U'Unchecked_Access, U'Unchecked_Access],
              [null], null, 7, [All_Rows'Unchecked_Access], Status);
            Assert (Status = 0, "full statistics call");
            Summary_Mean (All_Rows.Total, Full_Mean, E);
            Summary_Std_Dev (All_Rows.Total, Full_Dev, E);
            Call_Batch_Stats (0, 1, [Head'Unchecked_Access, U'Unchecked_Access, U'Unchecked_Access],
              [null], null, 7, [Chunks'Unchecked_Access], Status);
            Assert (Status = 0, "first chunk call");
            Summary_Std_Dev (Chunks.Total, V, E);
            Assert (E.Kind = No_Value, "one-row deviation");
            Join := Chunks;
            Call_Batch_Stats (0, 2, [Tail'Unchecked_Access, U'Unchecked_Access, U'Unchecked_Access],
              [null], null, 8, [Chunks'Unchecked_Access], Status);
            Assert (Status = 0, "chunk call");
            Call_Batch_Stats (0, 2, [Tail'Unchecked_Access, U'Unchecked_Access, U'Unchecked_Access],
              [null], null, 8, [Part'Unchecked_Access], Status);
            Assert (Status = 0, "merge part call");
            Stats_Merge (Join, Part, Status);
            Assert (Status = 0, "chunk merge");
            for Item of Summaries'[All_Rows.Total, Chunks.Total, Join.Total] loop
               Assert (Summary_Count (Item) = 3, "chunk count");
               Summary_Mean (Item, V, E); Near (V, Full_Mean);
               Summary_Std_Dev (Item, V, E); Near (V, Full_Dev);
               Summary_Min (Item, Row, V, E); Assert (Row = 7, "absolute min");
               Summary_Max (Item, Row, V, E); Assert (Row = 9, "absolute max");
            end loop;
         end;
         --  Given global table errors, when called, then all caller results stay unchanged.
         W.Convert_Table ([1.0], [], "m", Table_Output, Table_Errors, TS, E);
         Assert (E.Kind = Invalid_Input and Image (E.Name) = "from_units", "table lengths");
         W.Convert_Table ([1.0], [To_Text ("m")], "bad", Table_Output, Table_Errors, TS, E);
         Assert (E.Kind = Unknown_Unit and Table_Output = W.Values'[-99.0, -99.0, -99.0],
                 "table target atomic");
         declare
            O : W.Values (1 .. 0);
            R : W.Errors (1 .. 0);
         begin
            W.Convert_Table ([], [], "m", O, R, TS, E);
            Assert (E.Kind = Ok and TS.Converted = 0 and TS.Failed = 0
                    and not TS.Has_First_Failed, "empty table");
         end;
      end Run;
   end Checks;
   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);
   procedure Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Single.Run (True);
      Double.Run (True);
   end Replay;
   procedure Edges (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Single.Run (False);
      Double.Run (False);
   end Edges;
end Test_Bulk;
