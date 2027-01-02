with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Environment_Variables;
with Ada.Directories;
with Ada.Text_IO;
with Random_Cases;
with Random_Support;

--  Reads the table of `python3 -I tools/random_check.py --table FILE` (the name is in
--  RICEMATH_RANDOM_TABLE) and calls each function of the table that Ada has.
package body Random_Tests is

   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("random inputs"));

   function Env (Key : String) return String is
     (if Ada.Environment_Variables.Exists (Key) then Ada.Environment_Variables.Value (Key) else "");

   procedure Random_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Required : constant Boolean := Env ("RICEMATH_RANDOM_REQUIRED") = "1";
      Path : constant String := Env ("RICEMATH_RANDOM_TABLE");
      F : Ada.Text_IO.File_Type;
      Line : String (1 .. 8192);
      Last : Natural;
      Cases, Skipped : Natural := 0;
   begin
      if Path = "" then
         Assert (not Required, "random inputs: RICEMATH_RANDOM_TABLE is not set");
         Ada.Text_IO.Put_Line ("random inputs: RICEMATH_RANDOM_TABLE is not set; not run");
         return;
      end if;
      Assert (Ada.Directories.Exists (Path), "random inputs: the table is missing: " & Path);
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         Ada.Text_IO.Get_Line (F, Line, Last);
         if Last = Line'Last then
            Assert (False, "random inputs: a line of the table is too long");
         elsif Last >= 7 and then Line (1 .. 7) = "# seed " then
            Random_Support.Set_Seed (Line (8 .. Last));
         elsif Last > 0 and then Line (1) /= '#' then
            declare
               First, Stop : Natural;
               Usable, Found : Boolean;
            begin
               Random_Support.Load_Row (Line (1 .. Last), First, Stop, Usable);
               if Usable then
                  Random_Cases.Dispatch (Line (First .. Stop), Found);
                  if Found then
                     Cases := Cases + 1;
                  else
                     Skipped := Skipped + 1;
                  end if;
               else
                  Skipped := Skipped + 1;
               end if;
            end;
         end if;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Random_Support.Seed_Last > 0, "random inputs: the table has no seed line");
      Ada.Text_IO.Put_Line ("random inputs: seed " & Random_Support.Seed (1 .. Random_Support.Seed_Last)
                            & ":" & Cases'Image & " cases checked," & Skipped'Image & " rows of functions not in Ada");
      Assert (Cases > 0, "random inputs: the table has no case for ada/");
      Assert (Random_Support.Failures = 0,
              "random inputs: failures" & Random_Support.Failures'Image
              & "; repeat with RICEMATH_RANDOM_SEED=" & Random_Support.Seed (1 .. Random_Support.Seed_Last));
   end Random_Inputs;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Random_Inputs'Access, "new random inputs agree with the Rust results and the plain functions");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Random_Tests;
