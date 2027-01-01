with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Characters.Latin_1;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Edl;                use Ricemath_Edl;
with Ricemath_Edl.Entry_Dynamics; use Ricemath_Edl.Entry_Dynamics;
with Ricemath_Edl.Settings;
with Ricemath_Edl.Uncertainty;      use Ricemath_Edl.Uncertainty;
with Test_Support;                use Test_Support;

package body Entry_Tests is

   use AUnit.Assertions;
   use Ada.Numerics.Long_Elementary_Functions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("entry"));

   Deg : constant Long_Float := Ada.Numerics.Pi / 180.0;

   function Plain (Name : String; X : Real_Array) return Result is
   begin
      if Name = "ballistic_coefficient" then
         return Ballistic_Coefficient (X (1), X (2), X (3));
      elsif Name = "ballistic_entry_speed" then
         return Ballistic_Entry_Speed (X (1), X (2), X (3), X (4), X (5));
      elsif Name = "ballistic_peak_deceleration" then
         return Ballistic_Peak_Deceleration (X (1), X (2), X (3));
      elsif Name = "ballistic_peak_density" then
         return Ballistic_Peak_Density (X (1), X (2), X (3));
      elsif Name = "ballistic_peak_speed" then
         return Ballistic_Peak_Speed (X (1));
      elsif Name = "glide_speed" then
         return Glide_Speed (X (1), X (2), X (3), X (4), X (5), X (6));
      else
         return Glide_Range (X (1), X (2), X (3), X (4));
      end if;
   end Plain;

   function Prop (Name : String; X, U : Real_Array) return Uncertain_Result is
   begin
      if Name = "ballistic_coefficient" then
         return Ballistic_Coefficient_Propagate (X, U);
      elsif Name = "ballistic_entry_speed" then
         return Ballistic_Entry_Speed_Propagate (X, U);
      elsif Name = "ballistic_peak_deceleration" then
         return Ballistic_Peak_Deceleration_Propagate (X, U);
      elsif Name = "ballistic_peak_density" then
         return Ballistic_Peak_Density_Propagate (X, U);
      elsif Name = "ballistic_peak_speed" then
         return Ballistic_Peak_Speed_Propagate (X, U);
      elsif Name = "glide_speed" then
         return Glide_Speed_Propagate (X, U);
      else
         return Glide_Range_Propagate (X, U);
      end if;
   end Prop;

   function Is_Row (Name : String) return Boolean is
     (Name in "ballistic_coefficient" | "ballistic_entry_speed" | "ballistic_peak_deceleration"
        | "ballistic_peak_density" | "ballistic_peak_speed" | "glide_speed" | "glide_range");

   function Check_Value (Name : String) return Long_Float is
      F : Ada.Text_IO.File_Type;
      HT : constant Character := Ada.Characters.Latin_1.HT;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("tests/data/entry_dynamics.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Field (Line, HT, 1) = Name then
               Ada.Text_IO.Close (F);
               return Long_Float'Value (Field (Line, HT, 3));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      raise Constraint_Error with "no row " & Name;
   end Check_Value;

   --  Replay of tests/data/entry_dynamics.tsv, read in place: the data of the Rust, C, Python and JS tests.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      HT : constant Character := Ada.Characters.Latin_1.HT;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("tests/data/entry_dynamics.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
            Name : constant String := Field (Line, HT, 1);
         begin
            if Is_Row (Name) then
               declare
                  X : constant Real_Array := Split (Field (Line, HT, 2), ',');
                  G : constant Real_Array := Split (Field (Line, HT, 4), ',');
                  Want : constant Long_Float := Long_Float'Value (Field (Line, HT, 3));
                  R : constant Result := Plain (Name, X);
                  U : constant Uncertain_Result := Prop (Name, X, [for I in X'Range => 1.0]);
                  Scale : Long_Float := 0.0;
               begin
                  Rows := Rows + 1;
                  Assert (R.Status = Ok, Name & ": " & Message (R));
                  Assert (Rel (R.Value, Want) < 1.0E-12, Name & ": value");
                  Assert (U.Status = Ok and then U.Value = R.Value, Name & ": propagate value bits");
                  Assert (U.Count = X'Length and then G'Length = X'Length, Name & ": gradient length");
                  for Y of G loop
                     Scale := Long_Float'Max (Scale, abs Y);
                  end loop;
                  for I in G'Range loop
                     Assert (abs (U.Gradient (I) - G (I)) <= 1.0E-9 * abs G (I) + 1.0E-14 * Scale,
                             Name & ": gradient" & I'Image);
                  end loop;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows = 16, "rows of entry_dynamics.tsv: " & Rows'Image);
   end Replay;

   procedure Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Result := Ballistic_Peak_Deceleration_G (11000.0, -6.5 * Deg, 7200.0);
      Beta : constant Long_Float := 300.0;
      Rho_Peak : constant Result := Ballistic_Peak_Density (Beta, -6.5 * Deg, 7200.0);
      V : constant Result := Ballistic_Entry_Speed (11000.0, -6.5 * Deg, Rho_Peak.Value, 7200.0, Beta);
      L : constant Result := Glide_Range (6_471_000.0, 9.5, 6000.0, 1.2);
      P : constant Peak_Result := Ballistic_Peak_With_Surface (11000.0, -6.5 * Deg, 1.2, 7200.0, 300.0);
      Q : constant Peak_Result := Ballistic_Peak_With_Surface (7000.0, -0.2, 1.2, 8000.0, 1.0E5);
   begin
      Assert (Rel (A.Value, Check_Value ("check_peak_g_11000_6.5deg_7200")) < 1.0E-12, "peak g");
      Assert (abs (A.Value - 35.68342044) < 1.0E-8, "peak g number");
      Assert (Rel (Rho_Peak.Value * V.Value ** 2 / (2.0 * Beta) / 9.80665, A.Value) < 1.0E-12, "density max");
      Assert (Rel (V.Value / 11000.0, 0.6065306597) < 1.0E-9, "speed ratio");
      Assert (Rel (Ballistic_Peak_Speed (11000.0).Value / 11000.0, Check_Value ("check_speed_ratio_at_peak")) < 1.0E-15,
              "peak speed");
      Assert (abs (L.Value - 3_420_355.126_77) < 1.0E-4, "glide range");
      Assert (P.Status = Ok and then P.Reached, "peak reached");
      Assert (Rel (P.Deceleration / 9.80665, 35.68342044) < 1.0E-9, "peak with surface");
      Assert (Q.Status = Ok and then not Q.Reached and then Q.Density = 1.2, "peak not reached");
      Assert (Q.Speed = Ballistic_Entry_Speed (7000.0, -0.2, 1.2, 8000.0, 1.0E5).Value, "surface speed");
      Assert (Q.Deceleration < Ballistic_Peak_Deceleration (7000.0, -0.2, 8000.0).Value, "below the peak");
   end Numbers;

   --  One invalid input for each function.
   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Bad (R : Result; Arg : String) is
      begin
         Assert (R.Status = Out_Of_Range, Arg & ": status");
         Assert (Names.To_String (R.Argument) = Arg, Arg & ": argument " & Names.To_String (R.Argument));
      end Bad;
      Model : constant Entry_Model := (3.986E14, 6.371E6, 1.2, 7200.0, 300.0, 0.0, 0.0);
      Empty : Matrix (1 .. 0, 1 .. 5);
      Start : constant Real_Array := [6.371E6 + 120.0E3, 0.0, 11000.0, -0.3];
      Search : constant Corridor_Search :=
        (11000.0, 120.0E3, 0.5, 20_000, 245.0, -0.15, -0.16, -0.01, -0.15, 1.0E-4);
   begin
      Bad (Ballistic_Coefficient (0.0, 1.0, 1.0), "mass");
      Bad (Ballistic_Entry_Speed (11000.0, 0.0, 1.0, 7200.0, 300.0), "entry_angle");
      Bad (Ballistic_Peak_Deceleration (11000.0, -0.1, 0.0), "scale_height");
      Bad (Ballistic_Peak_Deceleration_G (-1.0, -0.1, 7200.0), "entry_speed");
      Bad (Ballistic_Peak_Density (300.0, 0.1, 7200.0), "entry_angle");
      Bad (Ballistic_Peak_Speed (0.0), "entry_speed");
      Bad (Glide_Speed (6.4E6, 9.5, 1.0, 300.0, 1.0, Ada.Numerics.Pi + 0.1), "bank");
      Bad (Glide_Range (6.4E6, 9.5, 8000.0, 1.0), "speed");
      Assert (Ballistic_Coefficient (Long_Float'Last, 1.0E-300, 1.0E-300).Status = Not_Finite, "overflow");
      Assert (Message (Ballistic_Coefficient (0.0, 1.0, 1.0)) = "argument `mass` is outside its range", "message");
      Assert (Ballistic_Peak_With_Surface (11000.0, -0.1, -1.0, 7200.0, 300.0).Status = Out_Of_Range, "surface");
      Assert (Names.To_String (Ballistic_Peak_With_Surface (11000.0, -0.1, -1.0, 7200.0, 300.0).Argument)
              = "surface_density", "surface argument");
      Assert (Names.To_String (Entry_Rates ([6.5E6, 0.0, 0.0, -0.1], 0.0, 300.0, 0.0, 0.0, 1.0).Argument)
              = "state", "rates state");
      Assert (Entry_Rates ([6.5E6, 0.0, 7500.0, -0.1], 0.0, 300.0, 0.0, 0.0, 1.0).Status = Ok, "rates ok");
      Assert (Integrate_Entry (Model, Start, 0.0, 5, 120.0E3, 1, Empty).Status = Out_Of_Range, "step");
      Assert (Names.To_String (Integrate_Entry (Model, Start, 0.0, 5, 120.0E3, 1, Empty).Argument) = "step",
              "step argument");
      Assert (Names.To_String (Integrate_Entry (Model, Start, 0.1, 0, 120.0E3, 1, Empty).Argument) = "max_steps",
              "max_steps argument");
      Assert (Entry_Corridor (Model, Search).Status = Out_Of_Range, "bracket");
      Assert (Names.To_String (Entry_Corridor (Model, Search).Argument) = "steep_bracket", "bracket argument");
      declare
         S : Settings.Settings_Type := Settings.Default;
         R : constant Result := Settings.Set (S, "standard_gravity", 3.7, 0.1);
      begin
         Assert (R.Status = Ok, "set");
         Assert (Ballistic_Peak_Deceleration_G_With (S, 11000.0, -0.1134, 7200.0).Value
                 > Ballistic_Peak_Deceleration_G (11000.0, -0.1134, 7200.0).Value, "setting changes result");
         S (1).Value := -1.0;
         Bad_Setting_Check : declare
            B : constant Result := Ballistic_Peak_Deceleration_G_With (S, 11000.0, -0.1, 7200.0);
         begin
            Assert (B.Status = Bad_Setting and then Names.To_String (B.Argument) = "standard_gravity",
                    "bad setting");
         end Bad_Setting_Check;
      end;
   end Invalid;

   procedure Uncertainty (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : Settings.Settings_Type := Settings.Default;
      Plain_G : constant Long_Float := Ballistic_Peak_Deceleration_G (11000.0, -0.1134, 7200.0).Value;
      R : constant Uncertain_Result :=
        Ballistic_Peak_Deceleration_G_U (S, (11000.0, 100.0), (-0.1134, 0.002), (7200.0, 50.0));
      Exact : constant Measured_Array := [(11000.0, 0.0), (-0.1134, 0.0), (7200.0, 0.0)];
      Corr : constant Matrix := [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Asym : constant Matrix := [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Alone : constant Uncertain_Result := Glide_Range_Propagate ([6.471E6, 9.5, 6000.0, 1.2], [1000.0, 0.01, 0.0, 0.0]);
      Plus : constant Uncertain_Result :=
        Glide_Range_Propagate ([6.471E6, 9.5, 6000.0, 1.2], [1000.0, 0.01, 0.0, 0.0],
                               [[1.0, 1.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
   begin
      Assert (R.Status = Ok and then R.Value = Plain_G and then R.Std_Dev > 0.0 and then R.Warning = None,
              "_u value");
      Assert (Settings.Set (S, "standard_gravity", 9.80665, 0.1).Status = Ok, "set sd");
      Assert (Rel (Ballistic_Peak_Deceleration_G_U (S, Exact (1), Exact (2), Exact (3)).Std_Dev,
                   Plain_G * 0.1 / 9.80665) < 1.0E-12, "setting variance");
      Assert (Glide_Range_U ((6.471E6, 1000.0), (9.5, 0.0), (6000.0, 10.0), (1.2, 0.1)).Value
              = Glide_Range (6.471E6, 9.5, 6000.0, 1.2).Value, "glide_range_u bits");
      Assert (Glide_Range_U ((6.471E6, 0.0), (9.5, 0.0), (6000.0, 0.0), (1.2, 0.0)).Std_Dev = 0.0, "exact");
      Assert (Ballistic_Peak_Speed_U ((1.0, 0.6)).Warning = Near_Limit, "near limit");
      Assert (Names.To_String (Ballistic_Entry_Speed_U
                ((11000.0, 0.0), (-0.01, 0.02), (0.0, 0.0), (7200.0, 0.0), (300.0, 0.0)).Argument) = "entry_angle",
              "near limit argument");
      Assert (Ballistic_Peak_Speed_Propagate ([1.0], [-1.0]).Status = Bad_Std_Dev, "negative std_dev");
      Assert (Ballistic_Peak_Speed_Propagate ([1.0], [1.0], [[2.0]]).Status = Bad_Correlation, "diagonal");
      Assert (Ballistic_Peak_Speed_Propagate ([0.0], [1.0]).Status = Out_Of_Range, "plain error");
      Assert (Ballistic_Peak_Deceleration_Propagate ([11000.0, -0.1134, 7200.0], [1.0, 1.0, 1.0], Asym).Status
              = Bad_Correlation, "asymmetric");
      Assert (Ballistic_Peak_Deceleration_Propagate ([11000.0, -0.1134, 7200.0], [200.0, 0.004, 0.0], Corr).Status
              = Ok, "correlated");
      Assert (Rel (Plus.Std_Dev, abs (Alone.Gradient (1) * 1000.0 + Alone.Gradient (2) * 0.01)) < 1.0E-12,
              "full correlation adds the terms");
      declare
         Names_2 : constant Name_Array :=
           [Names.To_Bounded_String ("first"), Names.To_Bounded_String ("second")];
         Open_2 : constant Flag_Array := [False, False];
         Zero_Deviation : constant Uncertain_Result :=
           Finish (0.0, [1.0E200, 1.0], [1.0, 1.0], [0.0, 1.0], No_Correlation, 0.0, Names_2, Open_2);
         Cancelled : constant Uncertain_Result :=
           Finish (0.0, [1.0E200, 1.0E200], [1.0, 1.0], [1.0, 1.0], [[1.0, -0.5], [-0.5, 1.0]],
                   0.0, Names_2, Open_2);
         Ordinary : constant Uncertain_Result :=
           Finish (0.0, [3.0, 4.0], [1.0, 1.0], [1.0, 1.0], No_Correlation, 0.0, Names_2, Open_2);
      begin
         Assert (Zero_Deviation.Status = Ok and then Zero_Deviation.Std_Dev = 1.0,
                 "zero deviation skips overflowing term");
         Assert (Cancelled.Status = Ok and then abs (Cancelled.Std_Dev / 1.0E200 - 1.0) < 1.0E-12,
                 "scaled correlated cancellation");
         Assert (Ordinary.Status = Ok and then Ordinary.Std_Dev = 5.0, "ordinary uncertainty");
      end;
      Assert (Ballistic_Coefficient_U ((1000.0, 1.0), (1.2, 0.0), (3.5, 0.0)).Status = Ok, "bc_u");
      Assert (Ballistic_Entry_Speed_U ((11000.0, 1.0), (-0.1, 0.0), (0.01, 0.0), (7200.0, 0.0), (300.0, 0.0)).Status = Ok,
              "bes_u");
      Assert (Ballistic_Peak_Deceleration_U ((11000.0, 1.0), (-0.1, 0.0), (7200.0, 0.0)).Status = Ok, "pd_u");
      Assert (Ballistic_Peak_Density_U ((300.0, 1.0), (-0.1, 0.0), (7200.0, 0.0)).Status = Ok, "ppd_u");
      Assert (Glide_Speed_U ((6.4E6, 1.0), (9.5, 0.0), (1.0E-4, 0.0), (300.0, 0.0), (1.0, 0.0), (0.0, 0.0)).Status = Ok,
              "gs_u");
   end Uncertainty;

   procedure Motion (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Long_Float := 6.5E6;
      V : constant Long_Float := 7500.0;
      G : constant Long_Float := -0.1;
      D : constant Rates_Result := Entry_Rates ([R, 0.3, V, G], 1.0E-4, 300.0, 0.5, 0.2, 3.986E14);
      Dv : constant Long_Float := -1.0E-4 * V * V / 600.0 - 3.986E14 / (R * R) * Sin (G);
      Dg : constant Long_Float :=
        1.0E-4 * V * 0.5 * Cos (0.2) / 600.0 - (3.986E14 / (R * R * V) - V / R) * Cos (G);
      Empty : Matrix (1 .. 0, 1 .. 5);

      function Earth (Rho0, Ld, Beta : Long_Float) return Entry_Model is
        ((3.986E14, 6.371E6, Rho0, 7200.0, Beta, Ld, 0.0));
   begin
      Assert (D.Status = Ok, "rates status");
      Assert (D.Rates (1) = V * Sin (G) and then D.Rates (2) = V * Cos (G) / R, "position rates");
      Assert (Rel (D.Rates (3), Dv) < 1.0E-14 and then Rel (D.Rates (4), Dg) < 1.0E-14, "speed and angle rates");

      --  No atmosphere: energy and angular momentum stay.
      declare
         M : constant Entry_Model := Earth (0.0, 0.0, 300.0);
         O : constant Entry_Outcome :=
           Integrate_Entry (M, [7.0E6, 0.0, 8000.0, -0.05], 1.0, 3000, 1.0E9, 1, Empty);
         E0 : constant Long_Float := 0.5 * 8000.0 ** 2 - 3.986E14 / 7.0E6;
         L0 : constant Long_Float := 7.0E6 * 8000.0 * Cos (-0.05);
      begin
         Assert (O.Status = Ok and then O.Reason_Of_End = Step_Limit, "step limit");
         Assert (Rel (0.5 * O.State (3) ** 2 - 3.986E14 / O.State (1), E0) < 1.0E-9, "energy");
         Assert (Rel (O.State (1) * O.State (3) * Cos (O.State (4)), L0) < 1.0E-9, "angular momentum");
         Assert (O.Peak_Deceleration = 0.0, "no deceleration");
      end;

      --  Stored path rows: start, steps 50, 100, 150.
      declare
         M : Entry_Model := Earth (1.2, 0.0, 300.0);
         Path : Matrix (1 .. 4, 1 .. 5);
         H0 : constant Long_Float := 15.0 * 7200.0;
         O : Entry_Outcome;
      begin
         M.Planet_Radius := 1.0E10;
         M.Mu := 1.0;
         O := Integrate_Entry (M, [1.0E10 + H0, 0.0, 11000.0, -60.0 * Deg], 0.05, 160, 200_000.0, 50, Path);
         Assert (O.Status = Ok and then O.Reason_Of_End = Step_Limit and then O.Stored = 4, "stored rows");
         Assert (Path (2, 1) = 2.5, "second row time");
         declare
            Rho : constant Long_Float := 1.2 * Exp (-(O.State (1) - 1.0E10) / 7200.0);
            Rho_S : constant Long_Float := 1.2 * Exp (-15.0);
            Expect : constant Result :=
              Ballistic_Entry_Speed (11000.0, -60.0 * Deg, Rho - Rho_S, 7200.0, 300.0);
         begin
            Assert (Rel (O.State (3), Expect.Value) < 1.0E-4, "agrees with the closed form");
         end;
      end;

      --  End reasons and peaks.
      declare
         M : constant Entry_Model := Earth (1.2, 0.0, 300.0);
         S : constant Real_Array := [6.371E6 + 120.0E3, 0.0, 11000.0, -0.3];
         O : constant Entry_Outcome := Integrate_Entry (M, S, 0.05, 200_000, 120.0E3, 1, Empty);
         Closed : constant Long_Float := Ballistic_Peak_Deceleration (11000.0, -0.3, 7200.0).Value;
         Lim : constant Entry_Outcome := Integrate_Entry (M, S, 0.1, 5, 120.0E3, 1, Empty);
         Skip : constant Entry_Outcome :=
           Integrate_Entry (Earth (1.2, 1.0, 300.0), [6.371E6 + 120.0E3, 0.0, 11000.0, -0.04],
                            0.2, 100_000, 120.0E3, 1, Empty);
      begin
         Assert (O.Reason_Of_End = Ground, "ground");
         Assert (O.Peak_Deceleration > 0.0 and then O.Peak_Deceleration_Height > 0.0, "peak deceleration");
         Assert (O.Peak_Dynamic_Pressure > 0.0 and then O.Peak_Dynamic_Pressure_Height > 0.0, "peak q");
         Assert (Rel (O.Peak_Deceleration, Closed) < 0.1, "closed form");
         Assert (Lim.Reason_Of_End = Step_Limit and then Lim.Steps = 5, "five steps");
         Assert (Skip.Reason_Of_End = Left_Atmosphere, "skip");
      end;
   end Motion;

   procedure Corridor (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      M : constant Entry_Model := (3.986E14, 6.371E6, 1.2, 7200.0, 300.0, 0.3, 0.0);
      Search : Corridor_Search :=
        (11000.0, 120.0E3, 0.5, 20_000, 25.0 * 9.80665, -0.15, -0.5, -0.01, -0.15, 1.0E-4);
      C : constant Corridor_Result := Entry_Corridor (M, Search);
      Empty : Matrix (1 .. 0, 1 .. 5);
      function Run (A : Long_Float) return Entry_Outcome is
        (Integrate_Entry (M, [6.371E6 + 120.0E3, 0.0, 11000.0, A], 0.5, 20_000, 120.0E3, 1, Empty));
   begin
      Assert (C.Status = Ok and then C.Shallowest > C.Steepest, "corridor");
      Assert (Run (C.Steepest).Peak_Deceleration <= Search.Deceleration_Limit, "steepest is allowed");
      Assert (Run (C.Steepest - 2.0E-4).Peak_Deceleration > Search.Deceleration_Limit, "steeper is not");
      Assert (Run (C.Shallowest).Reason_Of_End /= Left_Atmosphere, "shallowest stays");
      Assert (Run (C.Shallowest + 2.0E-4).Reason_Of_End = Left_Atmosphere, "shallower skips");
      Search.Steep_Second := -0.16;
      Assert (Names.To_String (Entry_Corridor (M, Search).Argument) = "steep_bracket", "steep bracket");
      Search.Steep_Second := -0.5;
      Search.Shallow_First := -0.15;
      Search.Shallow_Second := -0.2;
      Assert (Names.To_String (Entry_Corridor (M, Search).Argument) = "shallow_bracket", "shallow bracket");
      Search.Shallow_First := -0.01;
      Search.Shallow_Second := -0.15;
      Search.Deceleration_Limit := 0.01 * 9.80665;
      Assert (Entry_Corridor (M, Search).Status /= Ok, "limit too small");
   end Corridor;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Replay'Access, "replay of tests/data/entry_dynamics.tsv");
      AUnit.Test_Cases.Registration.Register_Routine (T, Numbers'Access, "numbers of the reference checks");
      AUnit.Test_Cases.Registration.Register_Routine (T, Invalid'Access, "one invalid input for each function");
      AUnit.Test_Cases.Registration.Register_Routine (T, Uncertainty'Access, "uncertain forms");
      AUnit.Test_Cases.Registration.Register_Routine (T, Motion'Access, "equations of motion and integration");
      AUnit.Test_Cases.Registration.Register_Routine (T, Corridor'Access, "corridor by bisection");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Entry_Tests;
