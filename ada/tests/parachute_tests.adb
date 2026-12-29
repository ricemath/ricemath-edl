with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Ricemath_Edl;           use Ricemath_Edl;
with Ricemath_Edl.Parachute; use Ricemath_Edl.Parachute;
with Ricemath_Edl.Settings;
with Test_Support;           use Test_Support;

package body Parachute_Tests is

   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("parachute"));

   function Plain (Name : String; X : Real_Array) return Result is
   begin
      if Name = "descent_rate" then
         return Descent_Rate (X (1), X (2), X (3), X (4));
      elsif Name = "drag_area_for_rate" then
         return Drag_Area_For_Rate (X (1), X (2), X (3), X (4));
      elsif Name = "canopy_diameter" then
         return Canopy_Diameter (X (1), X (2));
      elsif Name = "filling_time" then
         return Filling_Time (X (1), X (2), X (3));
      elsif Name = "opening_load" then
         return Opening_Load (X (1), X (2), X (3), X (4));
      else
         return Opening_Load_G (X (1), X (2), X (3), X (4), X (5));
      end if;
   end Plain;

   function Prop (Name : String; X, U : Real_Array) return Uncertain_Result is
   begin
      if Name = "descent_rate" then
         return Descent_Rate_Propagate (X, U);
      elsif Name = "drag_area_for_rate" then
         return Drag_Area_For_Rate_Propagate (X, U);
      elsif Name = "canopy_diameter" then
         return Canopy_Diameter_Propagate (X, U);
      elsif Name = "filling_time" then
         return Filling_Time_Propagate (X, U);
      elsif Name = "opening_load" then
         return Opening_Load_Propagate (X, U);
      else
         return Opening_Load_G_Propagate (Settings.Default, X, U);
      end if;
   end Prop;

   --  Replay of tests/data/parachute.tsv, read in place: the data of the Rust, C, Python and JS tests.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      HT : constant Character := Ada.Characters.Latin_1.HT;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("tests/data/parachute.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
            Name : constant String := Field (Line, HT, 1);
            Args : constant String := Field (Line, HT, 2);
            Want : constant String := Field (Line, HT, 3);
            Grad : constant String := Field (Line, HT, 4);
         begin
            if Name in "descent_rate" | "drag_area_for_rate" | "canopy_diameter" | "filling_time"
              | "opening_load" | "opening_load_g" and then Grad /= ""
            then
               declare
                  X : constant Real_Array := Split (Args, ',');
                  G : constant Real_Array := Split (Grad, ',');
                  R : constant Result := Plain (Name, X);
                  U : constant Uncertain_Result := Prop (Name, X, [for I in X'Range => 1.0]);
               begin
                  Rows := Rows + 1;
                  Assert (R.Status = Ok, Name & ": " & Message (R));
                  Assert (Rel (R.Value, Long_Float'Value (Want)) < 1.0E-12, Name & ": value");
                  Assert (U.Status = Ok and then U.Value = R.Value, Name & ": propagate value bits");
                  Assert (U.Count = X'Length, Name & ": gradient length");
                  for I in G'Range loop
                     Assert (Rel (U.Gradient (I), G (I)) < 1.0E-9, Name & ": gradient" & I'Image);
                  end loop;
               end;
            elsif Name in "descent_rate" | "drag_area_for_rate" | "canopy_diameter" | "filling_time"
              | "opening_load" | "opening_load_g"
            then
               Rows := Rows + 1;
               Assert (Rel (Plain (Name, Split (Args, ',')).Value, Long_Float'Value (Want)) < 1.0E-12,
                       Name & ": value");
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows > 0, "no replay row found");
   end Replay;

   --  One invalid input for each function.
   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Bad (R : Result; Arg : String) is
      begin
         Assert (R.Status = Out_Of_Range, Arg & ": status");
         Assert (Names.To_String (R.Argument) = Arg, Arg & ": argument");
      end Bad;
   begin
      Bad (Descent_Rate (-1.0, 9.8, 1.2, 40.0), "mass");
      Bad (Drag_Area_For_Rate (1.0, 9.8, 1.2, 0.0), "rate");
      Bad (Canopy_Diameter (40.0, 0.0), "drag_coefficient");
      Bad (Filling_Time (8.0, 10.0, -5.0), "speed");
      Bad (Opening_Load (2000.0, 40.0, 1.5, 1.5), "load_reduction_factor");
      Bad (Opening_Load_G (2000.0, 40.0, 1.5, 0.5, 0.0), "mass");
      Assert (Message (Descent_Rate (-1.0, 9.8, 1.2, 40.0)) = "argument `mass` is outside its range",
              "message");
      Assert (Descent_Rate (1.0E300, 1.0E300, 1.0E-300, 1.0E-300).Status = Not_Finite, "overflow");
      declare
         S : Settings.Settings_Type := Settings.Default;
         R : constant Result := Settings.Set (S, "standard_gravity", 3.7, 0.1);
         G : constant Result := Opening_Load_G_With (S, 2000.0, 40.0, 1.5, 0.5, 100.0);
      begin
         Assert (R.Status = Ok, "set");
         Assert (G.Value > Opening_Load_G (2000.0, 40.0, 1.5, 0.5, 100.0).Value, "setting changes result");
         S (1).Value := -1.0;
         Assert (Opening_Load_G_With (S, 2000.0, 40.0, 1.5, 0.5, 100.0).Status = Bad_Setting, "bad setting");
      end;
   end Invalid;

   procedure Uncertainty (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant Real_Array := [100.0, 9.80665, 1.225, 40.0];
      Bad_Sd : constant Real_Array := [1.0, 1.0, -1.0, 1.0];
      C : constant Matrix := [[1.0, 0.5, 0.0, 0.0], [0.4, 1.0, 0.0, 0.0],
                              [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
      Corr : constant Matrix := [[1.0, 1.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0],
                                 [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
      Ind : constant Uncertain_Result := Descent_Rate_Propagate (X, [1.0, 0.0, 0.0, 0.0]);
      Cor : constant Uncertain_Result := Descent_Rate_Propagate (X, [1.0, 0.1, 0.0, 0.0], Corr);
   begin
      Assert (Descent_Rate_Propagate (X, Bad_Sd).Status = Bad_Std_Dev, "negative std_dev");
      Assert (Descent_Rate_Propagate (X, [1.0, 1.0, 1.0, 1.0], C).Status = Bad_Correlation, "asymmetric");
      Assert (Descent_Rate_Propagate (X, [100.0, 0.0, 0.0, 0.0]).Warning = Near_Limit, "near limit");
      Assert (Rel (Ind.Std_Dev, abs Ind.Gradient (1)) < 1.0E-12, "std_dev is gradient times std_dev");
      Assert (Cor.Status = Ok and then Cor.Std_Dev > 0.0, "correlated");
      Assert (Opening_Load_Propagate ([2000.0, 40.0, 1.5, 0.99], [1.0, 0.0, 0.0, 0.1]).Warning = Near_Limit,
              "near limit at 1");
   end Uncertainty;

   --  within_deployment_limits, wind_drift, landing_ellipse and the _U forms.
   procedure More (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      HT : constant Character := Ada.Characters.Latin_1.HT;
      Drift_Rows, Share_Rows : Natural := 0;
      Lim : constant Deployment_Limits := (0.1, 0.9, 500.0, 5000.0);
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("tests/data/parachute.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
            Name : constant String := Field (Line, HT, 1);
         begin
            if Name = "drift_cov" then
               declare
                  Args : constant String := Field (Line, HT, 2);
                  Bar : array (1 .. 8) of Natural := (others => Args'First - 1);
                  Count : Natural := 0;
                  Want : constant Real_Array := Split (Field (Line, HT, 3), ',');
               begin
                  for I in Args'Range loop
                     if Args (I) = '|' then
                        Count := Count + 1;
                        Bar (Count) := I;
                     end if;
                  end loop;
                  declare
                     H : constant Real_Array := Split (Args (Args'First .. Bar (1) - 1), ';');
                     V : constant Real_Array := Split (Args (Bar (1) + 1 .. Bar (2) - 1), ';');
                     E : constant Real_Array := Split (Args (Bar (2) + 1 .. Bar (3) - 1), ';');
                     N : constant Real_Array := Split (Args (Bar (3) + 1 .. Bar (4) - 1), ';');
                     R : constant Wind_Drift_Result := Wind_Drift (H, V, E, N);
                  begin
                     Assert (R.Status = Ok, "drift status");
                     Assert (Rel (R.East, Want (1)) < 1.0E-12, "drift east");
                     Assert (Rel (R.North, Want (2)) < 1.0E-12, "drift north");
                     Assert (Rel (R.Time, Want (3)) < 1.0E-12, "drift time");
                     Drift_Rows := Drift_Rows + 1;
                  end;
               end;
            elsif Name in "check_share_k1" | "check_share_k3" then
               declare
                  K : constant Long_Float := (if Name = "check_share_k1" then 1.0 else 3.0);
                  E : constant Ellipse_Result := Landing_Ellipse ([[1.0, 0.0], [0.0, 1.0]], K);
               begin
                  Assert (E.Status = Ok, "ellipse status");
                  Assert (Rel (E.Share_Inside, Long_Float'Value (Field (Line, HT, 3))) < 1.0E-12, Name);
                  Assert (Rel (E.Major, K) < 1.0E-14 and then Rel (E.Minor, K) < 1.0E-14, "axes");
                  Share_Rows := Share_Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Drift_Rows = 1 and then Share_Rows = 2, "rows of parachute.tsv missing");

      Assert (All_Within (Within_Deployment_Limits (0.5, 1000.0, Lim)), "inside");
      Assert (not Within_Deployment_Limits (0.95, 1000.0, Lim).Mach_Max, "mach above");
      Assert (not Within_Deployment_Limits (0.5, 100.0, Lim).Dynamic_Pressure_Min, "q below");
      Assert (Within_Deployment_Limits (-1.0, 1000.0, Lim).Status = Out_Of_Range, "bad mach");
      Assert (Names.To_String (Within_Deployment_Limits (0.5, 1000.0, (0.9, 0.1, 1.0, 2.0)).Argument)
              = "limits", "bad limits");
      Assert (Wind_Drift ([1.0, 2.0], [1.0], [0.0, 0.0], [0.0, 0.0]).Status = Out_Of_Range, "layers");
      Assert (Names.To_String (Wind_Drift ([0.0], [1.0], [0.0], [0.0]).Argument) = "layer_heights", "height");
      Assert (Landing_Ellipse ([[1.0, 0.5], [0.0, 1.0]], 1.0).Status = Out_Of_Range, "asymmetric");
      Assert (Landing_Ellipse ([[1.0, 2.0], [2.0, 1.0]], 1.0).Status = Out_Of_Range, "not semidefinite");
      Assert (Names.To_String (Landing_Ellipse ([[1.0, 0.0], [0.0, 1.0]], 0.0).Argument) = "k", "k");
      declare
         U : constant Uncertain_Result := Descent_Rate_U ((100.0, 1.0), (9.80665, 0.0), (1.225, 0.0), (40.0, 0.0));
         P : constant Uncertain_Result := Descent_Rate_Propagate ([100.0, 9.80665, 1.225, 40.0], [1.0, 0.0, 0.0, 0.0]);
      begin
         Assert (U.Status = Ok and then U.Std_Dev = P.Std_Dev, "_u equals _propagate");
         Assert (Drag_Area_For_Rate_U ((100.0, 1.0), (9.8, 0.0), (1.2, 0.0), (6.3, 0.0)).Status = Ok, "drag_area_u");
         Assert (Canopy_Diameter_U ((40.0, 1.0), (0.8, 0.0)).Status = Ok, "diameter_u");
         Assert (Filling_Time_U ((8.0, 0.0), (10.0, 1.0), (50.0, 0.0)).Status = Ok, "filling_u");
         Assert (Opening_Load_U ((2000.0, 0.0), (40.0, 1.0), (1.5, 0.0), (0.5, 0.0)).Status = Ok, "load_u");
         Assert (Opening_Load_G_U (Settings.Default, (2000.0, 0.0), (40.0, 1.0), (1.5, 0.0), (0.5, 0.0), (100.0, 0.0)).Status = Ok, "load_g_u");
      end;
   end More;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, More'Access, "limits, drift, ellipse and _u forms");
      AUnit.Test_Cases.Registration.Register_Routine (T, Replay'Access, "replay of tests/data/parachute.tsv");
      AUnit.Test_Cases.Registration.Register_Routine (T, Invalid'Access, "one invalid input for each function");
      AUnit.Test_Cases.Registration.Register_Routine (T, Uncertainty'Access, "uncertain forms");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Parachute_Tests;
