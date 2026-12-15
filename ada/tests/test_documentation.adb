with Ada.Characters.Handling;
with Ada.Directories, Ada.Strings.Fixed, Ada.Strings.Unbounded, Ada.Text_IO;
with Units_Glue_Example;
with AUnit.Assertions; use AUnit.Assertions;
package body Test_Documentation is
   use Ada.Text_IO, Ada.Strings.Unbounded;
   function Read (Path : String) return String is
      F : File_Type; S : Unbounded_String;
   begin
      Open (F, In_File, Path); while not End_Of_File (F) loop
         Append (S, Get_Line (F) & ASCII.LF); end loop;
      Close (F); return To_String (S); end Read;
   procedure Blocks (Page : String) is Output : File_Type;
      procedure Compare (Marker, Actual : String) is
         Start : Natural := Ada.Strings.Fixed.Index (Page, Marker);
         Line : Positive := 1; Pos : Natural := 0; begin
         Assert (Start /= 0, "missing example block " & Marker);
         Start := Ada.Strings.Fixed.Index (Page, "```", Start) + 3;
         Start := Ada.Strings.Fixed.Index (Page, String'(1 => ASCII.LF), Start) + 1;
         for I in Page'First .. Start - 1 loop
            if Page (I) = ASCII.LF then Line := Line + 1; end if;
         end loop;
         for C of Actual loop
            Assert (Start + Pos <= Page'Last and then Page (Start + Pos) = C,
                    "docs/ada.md line" & Line'Image & ": " & Marker & " differs");
            Pos := Pos + 1;
            if C = ASCII.LF then Line := Line + 1; end if;
         end loop;
         Assert (Page (Start + Pos .. Start + Pos + 2) = "```",
                 "docs/ada.md line" & Line'Image & ": extra example line");
      end Compare;
   begin
      --  Given the example, when run, then source and every output line match the page.
      Compare ("<!-- ada-example-source -->", Read ("ada/examples/units_glue_example.adb"));
      Create (Output, Out_File, "target/ada/example-output.txt");
      Set_Output (Output);
      begin
         Units_Glue_Example;
      exception
         when others => Set_Output (Standard_Output); Close (Output); raise;
      end;
      Set_Output (Standard_Output); Close (Output);
      Compare ("<!-- ada-example-output -->", Read ("target/ada/example-output.txt"));
   end Blocks;
   procedure Section (Page, Name : String) is
      use Ada.Strings.Fixed;
      Lower : constant String := Ada.Characters.Handling.To_Lower (Page);
      Start : Natural := Index (Lower, "### `" & Ada.Characters.Handling.To_Lower (Name) & "`");
      Stop : Natural;
   begin
      if Start = 0 then
         Start := Index (Lower, "(ada `" & Ada.Characters.Handling.To_Lower (Name) & "`)");
      end if;
      Assert (Start /= 0, "undocumented Ada declaration: " & Name);
      Stop := Index (Lower, ASCII.LF & "##", Start);
      if Stop = 0 then Stop := Lower'Last + 1; end if;
      declare
         Body_Text : constant String := Lower (Start .. Stop - 1);
      begin
         Assert (Index (Body_Text, "call") /= 0 and then Index (Body_Text, "unit") /= 0
                 and then Index (Body_Text, "error") /= 0 and then Index (Body_Text, "example") /= 0,
                 "Ada section needs call, units, errors and example: " & Name);
      end;
   end Section;
   procedure Check (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      Page : constant String := Read ("docs/ada.md");
      Meta : constant String := Read ("ada/alire.toml");
      Search : Ada.Directories.Search_Type; Entry_Info : Ada.Directories.Directory_Entry_Type;
      function Has (S, Part : String) return Boolean is (Ada.Strings.Fixed.Index (S, Part) /= 0);
      procedure Declarations (Path : String) is
         F : File_Type;
      begin
         Open (F, In_File, Path);
         while not End_Of_File (F) loop
            declare
               S : constant String := Ada.Strings.Fixed.Trim (Get_Line (F), Ada.Strings.Both);
               Start : Natural := 0; begin
               exit when S = "private";
               if S'Length > 10 and then S (1 .. 10) = "procedure " then Start := 11;
               elsif S'Length > 9 and then S (1 .. 9) = "function " then Start := 10;
               end if;
               if Start /= 0 then
                  declare
                     Stop : Natural := Start; begin
                     while Stop <= S'Last and then S (Stop) not in ' ' | '(' | ';' loop
                        Stop := Stop + 1;
                     end loop;
                     Section (Page, S (Start .. Stop - 1));
                  end;
               end if;
            end;
         end loop;
         Close (F);
      end Declarations;
      procedure Field (Value : String) is begin Assert (Has (Meta, Value), "Alire field: " & Value); end Field;
   begin
      Blocks (Page);
      --  Given the public specs, when checked, then each declaration has a page section.
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Entry_Info);
         Declarations (Ada.Directories.Full_Name (Entry_Info));
      end loop;
      Ada.Directories.End_Search (Search);
      --  Given metadata, when read, then the owner fields and short description are present.
      Field ("authors = [""Kevin J. Rice""]"); Field ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Field ("maintainers-logins = [""justanyone""]"); Field ("licenses = ""MIT OR Apache-2.0""");
      Field ("website = ""https://ricemath.com/unitsglue""");
      Field ("long-description = "); Field ("tags = [");
      declare
         First : constant Natural := Ada.Strings.Fixed.Index (Meta, "description = """) + 15;
         Last : constant Natural := Ada.Strings.Fixed.Index (Meta, """", First);
      begin
         Assert (First > 15 and then Last > First and then Last - First <= 72,
                 "Alire description must have 1 to 72 characters");
      end;
   end Check;
end Test_Documentation;
