with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Ricemath_Edl;          use Ricemath_Edl;
with Ricemath_Edl.Heating;  use Ricemath_Edl.Heating;
with Ricemath_Edl.Settings;
with Test_Support;          use Test_Support;

package body Heating_Tests is

   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("heating"));

   --  Plain value and the propagate form (zero standard deviations) of the function Name.
   procedure Run
     (Name : String; X : Real_Array; Plain_Value : out Long_Float; U : out Uncertain_Result)
   is
      Z : constant Real_Array (X'Range) := (others => 0.0);
      R : Result;
   begin
      if Name = "convective_mars" or else Name = "convective_air" then
         declare
            Key : constant String := (if Name = "convective_mars" then Sutton_Graves_Mars else Tr_R376_Air);
         begin
            R := Convective_Heat_Flux (X (1), X (2), X (3), Key);
            U := Convective_Heat_Flux_Propagate (Key, X, Z);
         end;
      elsif Name = "convective_enthalpy_air" then
         R := Convective_Heat_Flux_Enthalpy (X (1), X (2), X (3), X (4), Tr_R376_Air);
         U := Convective_Heat_Flux_Enthalpy_Propagate (Tr_R376_Air, X, Z);
      elsif Name = "newtonian_velocity_gradient" then
         R := Newtonian_Velocity_Gradient (X (1), X (2), X (3), X (4));
         U := Newtonian_Velocity_Gradient_Propagate (X, Z);
      elsif Name = "fay_riddell" then
         R := Fay_Riddell_Heat_Flux (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8), X (9), X (10));
         U := Fay_Riddell_Heat_Flux_Propagate (Fay_Riddell_1958, X, Z);
      elsif Name = "venus_high" or else Name = "venus_low" then
         R := Radiative_Heat_Flux_Venus (X (1), X (2), X (3));
         U := Radiative_Heat_Flux_Venus_Propagate (Venus_Radiative, X, Z);
      elsif Name = "radiative_equilibrium_temperature" then
         R := Radiative_Equilibrium_Temperature (X (1), X (2));
         U := Radiative_Equilibrium_Temperature_Propagate (Settings.Default, X, Z);
      elsif Name = "ablated_mass_per_area" then
         R := Ablated_Mass_Per_Area (X (1), X (2));
         U := Ablated_Mass_Per_Area_Propagate (X, Z);
      elsif Name = "recession_depth" then
         R := Recession_Depth (X (1), X (2), X (3));
         U := Recession_Depth_Propagate (X, Z);
      else
         R := Shock_Standoff_Ratio (X (1), X (2), X (3));
         U := Shock_Standoff_Ratio_Propagate (X, Z);
      end if;
      Assert (R.Status = Ok and then U.Status = Ok, Name & ": status");
      Plain_Value := R.Value;
   end Run;

   --  Replay of tests/data/heating.tsv, read in place: the data of the Rust, C, Python and JS tests.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      HT : constant Character := Ada.Characters.Latin_1.HT;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("tests/data/heating.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
            Name : constant String := Field (Line, HT, 1);
            Want : constant String := Field (Line, HT, 3);
            Check : constant Boolean := Name'Length > 6 and then Name (Name'First .. Name'First + 5) = "check_";
         begin
            if Check then
               if Name = "check_temperature_1e6_0.85" then
                  Assert (Rel (Radiative_Equilibrium_Temperature (1.0E6, 0.85).Value, Long_Float'Value (Want)) < 1.0E-12,
                          Name);
               elsif Name = "check_mixture_co2_n2" then
                  declare
                     M : constant Uncertain_Result :=
                       Mixture_Coefficient ([Names.To_Bounded_String ("tr_r376_co2"),
                                             Names.To_Bounded_String ("tr_r376_n2")], [0.5, 0.5]);
                  begin
                     Assert (M.Status = Ok and then Rel (M.Value, Long_Float'Value (Want)) < 1.0E-12, Name);
                  end;
               elsif Name = "check_bracket_le_1" then
                  --  With Lewis 1 the result does not depend on the dissociation enthalpy.
                  Assert (Fay_Riddell_Heat_Flux (0.01, 1.0E-4, 1.0, 1.0E-4, 2.0E7, 1.0E6, 0.0, 0.71, 1.0, 5000.0).Value
                          = Fay_Riddell_Heat_Flux (0.01, 1.0E-4, 1.0, 1.0E-4, 2.0E7, 1.0E6, 1.0E7, 0.71, 1.0, 5000.0).Value,
                          Name);
               elsif Name = "check_air_forms_equal" then
                  declare
                     A : constant Result := Convective_Heat_Flux (0.002, 9000.0, 0.8, Tr_R376_Air);
                     B : constant Result :=
                       Convective_Heat_Flux_Enthalpy (0.002 * 9000.0 ** 2, 0.8, 9000.0 ** 2 / 2.0, 0.0, Tr_R376_Air);
                  begin
                     Assert (Rel (A.Value, B.Value) < 1.0E-12, Name);
                  end;
               end if;
            elsif Name /= "" then
               declare
                  X : constant Real_Array := Split (Field (Line, HT, 2), ',');
                  W : constant Real_Array := Split (Field (Line, HT, 4), ',');
                  V : Long_Float;
                  U : Uncertain_Result;
               begin
                  Run (Name, X, V, U);
                  Assert (V = U.Value, Name & ": propagate value bits");
                  Assert (Rel (V, Long_Float'Value (Want)) < 1.0E-12, Name & ": value");
                  Assert (U.Count = W'Length, Name & ": gradient length");
                  for I in W'Range loop
                     Assert (Rel (U.Gradient (I), W (I)) < 1.0E-9, Name & ": gradient" & I'Image);
                  end loop;
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows = 22, "rows of heating.tsv missing");
   end Replay;

   --  One invalid input for each function: the status and the name of the argument.
   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Bad (R : Result; Arg : String) is
      begin
         Assert (R.Status = Out_Of_Range, Arg & ": status");
         Assert (Names.To_String (R.Argument) = Arg, Arg & ": argument");
      end Bad;
      Mix : constant Uncertain_Result :=
        Mixture_Coefficient ([Names.To_Bounded_String ("tr_r376_co2")], [0.5]);
   begin
      Bad (Convective_Heat_Flux (-1.0, 5000.0, 1.0, Sutton_Graves_Mars), "density");
      Bad (Convective_Heat_Flux_Enthalpy (1.0E5, 1.0, 1.0E7, -1.0, Tr_R376_Air), "wall_enthalpy");
      Bad (Convective_Heat_Flux_Enthalpy (1.0E5, 1.0, 1.0E7, 0.0, Sutton_Graves_Mars), "set");
      Bad (Newtonian_Velocity_Gradient (1.0, 1.0E5, 1.0E5, 1.0), "p_e");
      Bad (Fay_Riddell_Heat_Flux (0.01, 1.0E-4, 1.0, 1.0E-4, 2.0E7, 1.0E6, 1.0E7, 0.71, 1.4, 0.0),
           "velocity_gradient");
      Bad (Fay_Riddell_Heat_Flux (0.01, 1.0E-4, 1.0, 1.0E-4, 1.0E6, 1.0E6, 1.0E7, 0.71, 1.4, 5000.0), "h_e");
      Bad (Radiative_Heat_Flux_Venus (1.0E-3, 12001.0, 0.5), "speed");
      Bad (Radiative_Heat_Flux_Venus (1.0E-3, 11000.0, 0.19), "nose_radius");
      Bad (Radiative_Equilibrium_Temperature (1.0E6, 1.5), "emissivity");
      Bad (Ablated_Mass_Per_Area (-1.0, 1.0), "heat_load");
      Bad (Recession_Depth (1.0, 1.0, 0.0), "density");
      Bad (Shock_Standoff_Ratio (1.0, 0.5, 0.3), "mach");
      Assert (Mix.Status = Out_Of_Range and then Names.To_String (Mix.Argument) = "parts", "mixture sum");
      Assert (Convective_Heat_Flux (1.0, 1.0, 1.0, "none").Status = Bad_Setting, "unknown set key");
      Assert (Radiative_Heat_Flux_Venus (1.0E-3, 12000.0, 0.75).Status = Ok, "upper limits are inside");
      declare
         S : Settings.Settings_Type := Settings.Default;
      begin
         S (S'First).Value := -1.0;
         Assert (Radiative_Equilibrium_Temperature_With (S, 1.0E6, 0.5).Status = Bad_Setting, "bad setting");
      end;
      Assert (Ablated_Mass_Per_Area_Propagate ([1.0, 1.0], [-1.0, 0.0]).Status = Bad_Std_Dev, "negative std_dev");
      Assert (Ablated_Mass_Per_Area_Propagate ([1.0, 1.0], [0.1, 0.1], [[1.0, 2.0], [2.0, 1.0]]).Status
              = Bad_Correlation, "bad correlation");
      Assert (Recession_Depth_U ((1.0, 0.1), (1.0, 0.1), (1.0, 0.1)).Std_Dev > 0.0, "_u form");
   end Invalid;

   --  Near a limit and near the seam of the Venus relation.
   procedure Warnings (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Uncertain_Result :=
        Radiative_Heat_Flux_Venus_U (Venus_Radiative, (1.0E-3, 0.0), (11000.0, 0.0), (0.21, 0.01));
      W : constant Uncertain_Result := Shock_Standoff_Ratio_U ((1.05, 0.1), (0.5, 0.0), (0.3, 0.0));
      Seam : constant Uncertain_Result :=
        Radiative_Heat_Flux_Venus_U (Venus_Radiative, (1.0E-3, 0.0), (10030.0, 50.0), (0.3, 0.0));
      Tiny : constant Uncertain_Result :=
        Radiative_Heat_Flux_Venus_U (Venus_Radiative, (1.0E-3, 0.0), (10028.0, 1.0E-4), (0.3, 0.0));
   begin
      Assert (R.Warning = Near_Limit and then Names.To_String (R.Argument) = "nose_radius", "radius warning");
      Assert (W.Warning = Near_Limit and then Names.To_String (W.Argument) = "mach", "mach warning");
      Assert (Seam.Status = Ok and then Seam.Warning = Near_Limit and then Seam.Std_Dev > 0.0, "seam warning");
      Assert (Tiny.Status = Unavailable, "seam unavailable");
   end Warnings;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Replay'Access, "replay of tests/data/heating.tsv");
      AUnit.Test_Cases.Registration.Register_Routine (T, Invalid'Access, "one invalid input for each function");
      AUnit.Test_Cases.Registration.Register_Routine (T, Warnings'Access, "warnings near the limits and the seam");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Heating_Tests;
