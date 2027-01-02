with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit; use type AUnit.Status;
with Ada.Command_Line;
with Parachute_Tests;
with Plasma_Tests;
with Heating_Tests;
with Entry_Tests;
with Coverage_Tests;
with Settings_Tests;
with Random_Tests;

procedure Test_Main is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Parachute_Tests.Suite);
      S.Add_Test (Plasma_Tests.Suite);
      S.Add_Test (Heating_Tests.Suite);
      S.Add_Test (Entry_Tests.Suite);
      S.Add_Test (Settings_Tests.Suite);
      S.Add_Test (Coverage_Tests.Suite);
      S.Add_Test (Random_Tests.Suite);
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Status   : AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Status := Runner (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
