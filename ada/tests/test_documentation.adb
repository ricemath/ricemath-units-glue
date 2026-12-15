with Ada.Directories, Ada.Strings.Fixed, Ada.Strings.Unbounded, Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
package body Test_Documentation is
   use Ada.Text_IO, Ada.Strings.Unbounded;
   function Read (Path : String) return String is
      F : File_Type;
      S : Unbounded_String;
   begin
      Open (F, In_File, Path);
      while not End_Of_File (F) loop
         Append (S, Get_Line (F) & ASCII.LF);
      end loop;
      Close (F);
      return To_String (S);
   end Read;
   procedure Check (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      Page : constant String := Read ("docs/ada.md");
      Meta : constant String := Read ("ada/alire.toml");
      Search : Ada.Directories.Search_Type;
      Entry_Info : Ada.Directories.Directory_Entry_Type;
      function Has (S, Part : String) return Boolean is
        (Ada.Strings.Fixed.Index (S, Part) /= 0);
      procedure Declarations (Path : String) is
         F : File_Type;
      begin
         Open (F, In_File, Path);
         while not End_Of_File (F) loop
            declare
               S : constant String := Ada.Strings.Fixed.Trim (Get_Line (F), Ada.Strings.Both);
               Start : Natural := 0;
            begin
               exit when S = "private";
               if S'Length > 10 and then S (1 .. 10) = "procedure " then Start := 11;
               elsif S'Length > 9 and then S (1 .. 9) = "function " then Start := 10;
               end if;
               if Start /= 0 then
                  declare
                     Stop : Natural := Start;
                  begin
                     while Stop <= S'Last and then S (Stop) not in ' ' | '(' | ';' loop
                        Stop := Stop + 1;
                     end loop;
                     Assert (Has (Page, "### `" & S (Start .. Stop - 1) & "`"),
                             "undocumented Ada declaration: " & S);
                  end;
               end if;
            end;
         end loop;
         Close (F);
      end Declarations;
      procedure Field (Value : String) is
      begin
         Assert (Has (Meta, Value), "Alire field: " & Value);
      end Field;
   begin
      --  Given the public specs, when checked, then each declaration has a page section.
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Entry_Info);
         Declarations (Ada.Directories.Full_Name (Entry_Info));
      end loop;
      Ada.Directories.End_Search (Search);
      --  Given metadata, when read, then the owner fields and short description are present.
      Field ("authors = [""Kevin J. Rice""]");
      Field ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Field ("maintainers-logins = [""justanyone""]");
      Field ("licenses = ""MIT OR Apache-2.0""");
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
