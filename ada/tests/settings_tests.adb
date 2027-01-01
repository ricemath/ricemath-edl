with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Edl;          use Ricemath_Edl;
with Ricemath_Edl.Settings; use Ricemath_Edl.Settings;
with Test_Support;          use Test_Support;

package body Settings_Tests is

   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("settings"));

   --  Each numeric default is equal to its row of spec/settings.tsv.
   procedure Defaults (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      HT : constant Character := Ada.Characters.Latin_1.HT;
      S : constant Settings_Type := Default;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("spec/settings.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Field (L, HT, 2) = "number" then
               declare
                  Found : Boolean;
                  E : constant Entry_Value := Get (S, Field (L, HT, 1), Found);
               begin
                  Rows := Rows + 1;
                  Assert (Found, "key " & Field (L, HT, 1));
                  Assert (Rel (E.Value, Long_Float'Value (Field (L, HT, 3))) < 1.0E-15, "default");
                  Assert (Rel (E.Std_Dev, Long_Float'Value (Field (L, HT, 4))) < 1.0E-12
                          or else E.Std_Dev = Long_Float'Value (Field (L, HT, 4)), "sd");
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows > 0, "no setting row");
      Assert (Validate (S).Status = Ok, "defaults are valid");
   end Defaults;

   procedure Changes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : Settings_Type := Default;
      Found : Boolean;
   begin
      Assert (Set (S, "unknown_key", 1.0).Status = Bad_Setting, "unknown key");
      Assert (Set (S, "standard_gravity", -1.0).Status = Out_Of_Range, "range");
      Assert (Set (S, "standard_gravity", 1.0, -0.1).Status = Bad_Std_Dev, "negative sd");
      Assert (Get (S, "standard_gravity", Found).Value = 9.80665 and then Found, "not changed after an error");
      Assert (Set (S, "standard_gravity", 3.71, 0.02).Status = Ok, "set");
      Assert (Get (S, "standard_gravity_sd", Found).Value = 0.02, "sd key");
      Assert (Found, "sd key found");
      Assert (Ada.Strings.Fixed.Index (Describe (S), "standard_gravity") > 0, "describe");
      Assert (Info_Count = Default'Length and then Info_Count > 0, "info count");
   end Changes;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Defaults'Access, "defaults equal spec/settings.tsv");
      AUnit.Test_Cases.Registration.Register_Routine (T, Changes'Access, "set, errors, describe");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Settings_Tests;
