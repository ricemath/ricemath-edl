with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ricemath_Edl.Catalog;
with Test_Support;          use Test_Support;

package body Coverage_Tests is

   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("coverage"));

   Prefix : constant String := "rm_edl_";

   function Has (List, Item : String) return Boolean is
     (Ada.Strings.Fixed.Index (',' & List & ',', ',' & Item & ',') > 0);

   function Ends_With (S, Tail : String) return Boolean is
     (S'Length >= Tail'Length and then S (S'Last - Tail'Length + 1 .. S'Last) = Tail);

   function Starts_With (S, Head : String) return Boolean is
     (S'Length >= Head'Length and then S (S'First .. S'First + Head'Length - 1) = Head);

   --  The text of a file in lower case; "" when the file is missing.
   function Lower_Text (Path : String) return String is
      F : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      if not Ada.Directories.Exists (Path) then
         return "";
      end if;
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         Append (Text, Ada.Characters.Handling.To_Lower (Ada.Text_IO.Get_Line (F)) & ' ');
      end loop;
      Ada.Text_IO.Close (F);
      return To_String (Text);
   end Lower_Text;

   --  The modules of the crate: the file names src/<module>.rs, separated by commas.
   function Source_Modules return String is
      Search : Ada.Directories.Search_Type;
      Item : Ada.Directories.Directory_Entry_Type;
      List : Unbounded_String;
   begin
      Ada.Directories.Start_Search (Search, Repo_File ("src"), "*.rs", [Ada.Directories.Ordinary_File => True, others => False]);
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         Append (List, Ada.Directories.Base_Name (Ada.Directories.Simple_Name (Item)) & ',');
      end loop;
      Ada.Directories.End_Search (Search);
      return To_String (List);
   end Source_Modules;

   function Module_Of (Name, Modules : String) return String is
      Best : Unbounded_String;
      Start : Positive := Modules'First;
   begin
      for I in Modules'Range loop
         if Modules (I) = ',' then
            declare
               M : constant String := Modules (Start .. I - 1);
            begin
               if Starts_With (Name, M & '_') and then M'Length > Length (Best) then
                  Best := To_Unbounded_String (M);
               end if;
               Start := I + 1;
            end;
         end if;
      end loop;
      return To_String (Best);
   end Module_Of;

   --  A function of the C header (not a _batch form) is in the Ada spec of its module with the
   --  same name: module_function[_u|_with|_propagate] is `function Function[_U|_With|_Propagate]`.
   procedure Coverage (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      Modules : constant String := Source_Modules;
      Missing : Unbounded_String;
      Seen : Unbounded_String;
      Counted : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("capi/include/ricemath_edl.h"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
            P : constant Natural := Ada.Strings.Fixed.Index (L, "int32_t " & Prefix);
         begin
            if L'Length > 0 and then P = L'First then
               declare
                  Start : constant Positive := P + 8 + Prefix'Length;
                  Stop : constant Natural := Ada.Strings.Fixed.Index (L (Start .. L'Last), "(");
                  Name : constant String := L (Start .. Stop - 1);
                  Module : constant String := Module_Of (Name, Modules);
               begin
                  Assert (Module /= "", "no module in src/ for the function " & Name);
                  --  Only the _batch forms are left out. The endings _u and _propagate stay.
                  if not Ends_With (Name, "_batch") then
                     declare
                        Spec : constant String :=
                          Lower_Text (Repo_File ("ada/src/ricemath_edl-" & Module & ".ads"));
                        Ada_Name : constant String := Name (Name'First + Module'Length + 1 .. Name'Last);
                        Found : constant Boolean :=
                          Ada.Strings.Fixed.Index (Spec, "function " & Ada_Name & ' ') > 0
                          or else Ada.Strings.Fixed.Index (Spec, "function " & Ada_Name & '(') > 0;
                     begin
                        Counted := Counted + 1;
                        if not Has (Ricemath_Edl.Catalog.Open_Modules, Module) and then not Found then
                           Append (Missing, Name & ' ');
                        end if;
                        if not Found then
                           Append (Seen, ',' & Module & ',');
                        end if;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Counted > 0, "no function found in the C header");
      Assert (Length (Missing) = 0, "functions missing in Ada: " & To_String (Missing));

      --  A module on the open list that has all its functions must leave the list.
      declare
         List : constant String := Ricemath_Edl.Catalog.Open_Modules & ',';
         Start : Positive := List'First;
      begin
         for I in List'Range loop
            if List (I) = ',' then
               declare
                  M : constant String := List (Start .. I - 1);
               begin
                  Assert (Ada.Strings.Fixed.Index (To_String (Seen), ',' & M & ',') > 0,
                          "module " & M & " is complete: remove it from Catalog.Open_Modules");
                  Start := I + 1;
               end;
            end if;
         end loop;
      end;
      Ada.Text_IO.Put_Line ("coverage: header functions checked" & Counted'Image);
   end Coverage;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Coverage'Access, "each function of the C header is in Ada; the open list is exact");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Coverage_Tests;
