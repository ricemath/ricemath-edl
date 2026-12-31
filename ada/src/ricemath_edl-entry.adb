with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Edl.Entry_Dynamics is

   use Ada.Numerics.Long_Elementary_Functions;

   --  Ported from src/entry.rs: the same checks in the same order, the same argument names.
   type Func is (F_Bc, F_Bes, F_Pd, F_Ppd, F_Pps, F_Gs, F_Gr);

   type Interval is record
      Lo, Hi : Long_Float;
      Lo_Closed, Hi_Closed : Boolean;
   end record;

   Infinity : constant Long_Float := Long_Float'Last;  --  with Hi_Closed: no upper limit
   Positive_Range : constant Interval := (0.0, Infinity, False, True);
   Non_Negative : constant Interval := (0.0, Infinity, True, True);
   Entry_Angle_Range : constant Interval := (-Ada.Numerics.Pi / 2.0, 0.0, True, False);
   Bank_Range : constant Interval := (-Ada.Numerics.Pi, Ada.Numerics.Pi, True, True);

   function Contains (I : Interval; V : Long_Float) return Boolean is
     (Is_Finite (V)
      and then (V > I.Lo or else (I.Lo_Closed and then V = I.Lo))
      and then (V < I.Hi or else (I.Hi_Closed and then V = I.Hi)));

   type Ranges is array (1 .. Max_Inputs) of Interval;

   N_Inputs : constant array (Func) of Positive := (3, 5, 3, 3, 1, 6, 4);

   Input_Ranges : constant array (Func) of Ranges :=
     (F_Bc => (others => Positive_Range),
      F_Bes => (Positive_Range, Entry_Angle_Range, Non_Negative, Positive_Range, Positive_Range, Positive_Range),
      F_Pd => (Positive_Range, Entry_Angle_Range, Positive_Range, others => Positive_Range),
      F_Ppd => (Positive_Range, Entry_Angle_Range, Positive_Range, others => Positive_Range),
      F_Pps => (others => Positive_Range),
      F_Gs => (Positive_Range, Positive_Range, Non_Negative, Positive_Range, Non_Negative, Bank_Range),
      F_Gr => (Positive_Range, Positive_Range, Positive_Range, Non_Negative, others => Positive_Range));

   type Name_Table is array (1 .. Max_Inputs) of access constant String;
   S_Mass : aliased constant String := "mass";
   S_Cd : aliased constant String := "drag_coefficient";
   S_Area : aliased constant String := "area";
   S_Ve : aliased constant String := "entry_speed";
   S_Ga : aliased constant String := "entry_angle";
   S_Rho : aliased constant String := "density";
   S_H : aliased constant String := "scale_height";
   S_Beta : aliased constant String := "ballistic_coefficient";
   S_Radius : aliased constant String := "radius";
   S_Gravity : aliased constant String := "gravity";
   S_Ld : aliased constant String := "ld";
   S_Bank : aliased constant String := "bank";
   S_Speed : aliased constant String := "speed";

   Input_Names : constant array (Func) of Name_Table :=
     (F_Bc => (S_Mass'Access, S_Cd'Access, S_Area'Access, others => null),
      F_Bes => (S_Ve'Access, S_Ga'Access, S_Rho'Access, S_H'Access, S_Beta'Access, null),
      F_Pd => (S_Ve'Access, S_Ga'Access, S_H'Access, others => null),
      F_Ppd => (S_Beta'Access, S_Ga'Access, S_H'Access, others => null),
      F_Pps => (S_Ve'Access, others => null),
      F_Gs => (S_Radius'Access, S_Gravity'Access, S_Rho'Access, S_Beta'Access, S_Ld'Access, S_Bank'Access),
      F_Gr => (S_Radius'Access, S_Gravity'Access, S_Speed'Access, S_Ld'Access, others => null));

   Finite_Argument : constant array (Func) of access constant String :=
     (F_Bc => S_Mass'Access, F_Bes | F_Pd | F_Pps => S_Ve'Access, F_Ppd => S_Beta'Access,
      F_Gs => S_Radius'Access, F_Gr => S_Speed'Access);

   function Fail (Kind : Status_Kind; Arg : String; Reason : String := "") return Result is
     (Status => Kind, Value => 0.0, Argument => Names.To_Bounded_String (Arg),
      Reason => Names.To_Bounded_String (Reason));

   function Log1p (X : Long_Float) return Long_Float is
      U : constant Long_Float := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Log (U) * X / (U - 1.0);
   end Log1p;

   --  The formulas. G gets the partial derivatives. Err is Ok or the failing status.
   procedure Core
     (F : Func; V : Real_Array; Value : out Long_Float; G : out Real_Array;
      Err : out Status_Kind; Arg : out Names.Bounded_String)
   is
      procedure Stop (Kind : Status_Kind; Name : String) is
      begin
         Err := Kind;
         Arg := Names.To_Bounded_String (Name);
      end Stop;
   begin
      Value := 0.0;
      G := (others => 0.0);
      Err := Ok;
      Arg := Names.Null_Bounded_String;
      if V'Length /= N_Inputs (F) then
         Err := Out_Of_Range;
         return;
      end if;
      for I in 1 .. N_Inputs (F) loop
         if not Contains (Input_Ranges (F) (I), V (V'First + I - 1)) then
            Stop (Out_Of_Range, Input_Names (F) (I).all);
            return;
         end if;
      end loop;
      declare
         X : constant Real_Array (1 .. N_Inputs (F)) := V;
         S, C, E, A : Long_Float;
      begin
         case F is
            when F_Bc =>
               Value := X (1) / (X (2) * X (3));
               G (1 .. 3) := (1.0 / (X (2) * X (3)), -Value / X (2), -Value / X (3));
            when F_Bes =>
               S := Sin (X (2));
               C := Cos (X (2));
               E := X (3) * X (4) / (2.0 * X (5) * S);
               A := Exp (E);
               Value := X (1) * A;
               G (1 .. 5) := (A, -Value * E * C / S, Value * X (4) / (2.0 * X (5) * S),
                              Value * E / X (4), -Value * E / X (5));
            when F_Pd =>
               E := Exp (1.0);
               S := Sin (X (2));
               C := Cos (X (2));
               A := -X (1) * X (1) * S / (2.0 * E * X (3));
               Value := A;
               G (1 .. 3) := (-X (1) * S / (E * X (3)), -X (1) * X (1) * C / (2.0 * E * X (3)),
                              -A / X (3));
            when F_Ppd =>
               S := Sin (X (2));
               C := Cos (X (2));
               Value := -X (1) * S / X (3);
               G (1 .. 3) := (-S / X (3), -X (1) * C / X (3), -Value / X (3));
            when F_Pps =>
               A := Exp (-0.5);
               Value := X (1) * A;
               G (1) := A;
            when F_Gs =>
               declare
                  Cb : constant Long_Float := Cos (X (6));
                  Sb : constant Long_Float := Sin (X (6));
                  K : constant Long_Float := X (3) * X (1) * X (5) * Cb / (2.0 * X (4));
                  D : constant Long_Float := 1.0 + K;
               begin
                  if D <= 0.0 then
                     Stop (Out_Of_Range, "bank");
                     return;
                  end if;
                  Value := Sqrt (X (2) * X (1) / D);
                  A := Value / (2.0 * D);
                  G (1 .. 6) :=
                    (Value / (2.0 * X (1) * D), Value / (2.0 * X (2)),
                     -A * X (1) * X (5) * Cb / (2.0 * X (4)), A * K / X (4),
                     -A * X (3) * X (1) * Cb / (2.0 * X (4)),
                     A * X (3) * X (1) * X (5) * Sb / (2.0 * X (4)));
               end;
            when F_Gr =>
               declare
                  Xr : constant Long_Float := X (3) * X (3) / (X (2) * X (1));
                  L : Long_Float;
                  Q : Long_Float;
               begin
                  if Xr >= 1.0 then
                     Stop (Out_Of_Range, "speed");
                     return;
                  end if;
                  L := -Log1p (-Xr);
                  Value := 0.5 * X (1) * X (4) * L;
                  Q := 1.0 - Xr;
                  G (1 .. 4) := (Value / X (1) - X (4) * Xr / (2.0 * Q),
                                 -0.5 * X (1) * X (4) * Xr / (X (2) * Q),
                                 X (1) * X (4) * Xr / (X (3) * Q), 0.5 * X (1) * L);
               end;
         end case;
      end;
      if not Is_Finite (Value) then
         Stop (Not_Finite, Finite_Argument (F).all);
         Value := 0.0;
      end if;
   end Core;

   function Plain (F : Func; V : Real_Array; Divisor : Long_Float := 1.0) return Result is
      Value : Long_Float;
      G : Real_Array (1 .. Max_Inputs);
      Err : Status_Kind;
      Arg : Names.Bounded_String;
   begin
      Core (F, V, Value, G, Err, Arg);
      if Err /= Ok then
         return (Status => Err, Value => 0.0, Argument => Arg, Reason => Names.Null_Bounded_String);
      end if;
      return (Status => Ok, Value => Value / Divisor, others => <>);
   end Plain;

   function Ballistic_Coefficient (Mass, Drag_Coefficient, Area : Long_Float) return Result is
     (Plain (F_Bc, (Mass, Drag_Coefficient, Area)));
   function Ballistic_Entry_Speed
     (Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient : Long_Float) return Result is
     (Plain (F_Bes, (Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient)));
   function Ballistic_Peak_Deceleration (Entry_Speed, Entry_Angle, Scale_Height : Long_Float) return Result is
     (Plain (F_Pd, (Entry_Speed, Entry_Angle, Scale_Height)));
   function Ballistic_Peak_Density (Ballistic_Coefficient, Entry_Angle, Scale_Height : Long_Float) return Result is
     (Plain (F_Ppd, (Ballistic_Coefficient, Entry_Angle, Scale_Height)));
   function Ballistic_Peak_Speed (Entry_Speed : Long_Float) return Result is
     (Plain (F_Pps, (1 => Entry_Speed)));
   function Glide_Speed (Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank : Long_Float) return Result is
     (Plain (F_Gs, (Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank)));
   function Glide_Range (Radius, Gravity, Speed, Ld : Long_Float) return Result is
     (Plain (F_Gr, (Radius, Gravity, Speed, Ld)));

   function Gravity_Of (S : Settings_Type) return Settings.Entry_Value is
      Found : Boolean;
   begin
      return Settings.Get (S, "standard_gravity", Found);
   end Gravity_Of;

   function Ballistic_Peak_Deceleration_G_With
     (S : Settings_Type; Entry_Speed, Entry_Angle, Scale_Height : Long_Float) return Result is
   begin
      if Settings.Validate (S).Status /= Ok then
         return Fail (Bad_Setting, "standard_gravity");
      end if;
      return Plain (F_Pd, (Entry_Speed, Entry_Angle, Scale_Height), Gravity_Of (S).Value);
   end Ballistic_Peak_Deceleration_G_With;

   function Ballistic_Peak_Deceleration_G (Entry_Speed, Entry_Angle, Scale_Height : Long_Float) return Result is
     (Ballistic_Peak_Deceleration_G_With (Settings.Default, Entry_Speed, Entry_Angle, Scale_Height));

   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "The branch count follows the formula table of one function; a split would hide the formula.");
   function Propagate
     (F : Func; Values, Std_Devs : Real_Array; Correlation : Matrix;
      Divisor : Long_Float := 1.0; Setting_Sd : Long_Float := 0.0) return Uncertain_Result
   is
      N : constant Positive := N_Inputs (F);
      Value : Long_Float;
      G : Real_Array (1 .. Max_Inputs);
      Err : Status_Kind;
      Arg : Names.Bounded_String;
      R : Uncertain_Result;
      Var : Long_Float := 0.0;
      Use_Corr : constant Boolean := Correlation'Length (1) /= 1 or else Correlation'Length (2) /= 1
        or else N = 1;
      Warned : Boolean := False;
   begin
      R.Count := N;
      Core (F, Values, Value, G, Err, Arg);
      if Err /= Ok then
         R.Status := Err;
         R.Argument := Arg;
         return R;
      end if;
      if Std_Devs'Length /= N then
         R.Status := Bad_Std_Dev;
         return R;
      end if;
      for I in 1 .. N loop
         declare
            U : constant Long_Float := Std_Devs (Std_Devs'First + I - 1);
         begin
            if not Is_Finite (U) or else U < 0.0 then
               R.Status := Bad_Std_Dev;
               R.Argument := Names.To_Bounded_String (Input_Names (F) (I).all);
               return R;
            end if;
         end;
      end loop;
      if Use_Corr then
         declare
            Why : constant String := Uncertainty.Bad_Corr (Correlation, N);
         begin
            if Why /= "" then
               R.Status := Bad_Correlation;
               R.Reason := Names.To_Bounded_String (Why);
               return R;
            end if;
         end;
      end if;
      Value := Value / Divisor;
      for I in 1 .. N loop
         G (I) := G (I) / Divisor;
      end loop;
      for I in 1 .. N loop
         if Std_Devs (Std_Devs'First + I - 1) /= 0.0 and then not Is_Finite (G (I)) then
            R.Status := Unavailable;
            R.Reason := Names.To_Bounded_String ("the derivative is not finite at this point");
            return R;
         end if;
      end loop;
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Si : constant Long_Float := Std_Devs (Std_Devs'First + I - 1);
               Sj : constant Long_Float := Std_Devs (Std_Devs'First + J - 1);
               R_Ij : constant Long_Float :=
                 (if I = J then 1.0
                  elsif Use_Corr then Correlation (Correlation'First (1) + I - 1,
                                                   Correlation'First (2) + J - 1)
                  else 0.0);
            begin
               if Si /= 0.0 and then Sj /= 0.0 then
                  Var := Var + G (I) * G (J) * Si * Sj * R_Ij;
               end if;
            end;
         end loop;
      end loop;
      if Setting_Sd /= 0.0 then
         Var := Var + (Value / Divisor * Setting_Sd) ** 2;
      end if;
      R.Value := Value;
      R.Std_Dev := Sqrt (Long_Float'Max (Var, 0.0));
      R.Gradient (1 .. N) := G (1 .. N);
      for I in 1 .. N loop
         declare
            V : constant Long_Float := Values (Values'First + I - 1);
            U : constant Long_Float := Std_Devs (Std_Devs'First + I - 1);
         begin
            if U > 0.0 and then not Warned
              and then not (Contains (Input_Ranges (F) (I), V - 2.0 * U)
                            and then Contains (Input_Ranges (F) (I), V + 2.0 * U))
            then
               Warned := True;
               R.Warning := Near_Limit;
               R.Argument := Names.To_Bounded_String (Input_Names (F) (I).all);
            end if;
         end;
      end loop;
      return R;
   end Propagate;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Ballistic_Coefficient_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Bc, Values, Std_Devs, Correlation));
   function Ballistic_Entry_Speed_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Bes, Values, Std_Devs, Correlation));
   function Ballistic_Peak_Deceleration_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Pd, Values, Std_Devs, Correlation));
   function Ballistic_Peak_Density_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Ppd, Values, Std_Devs, Correlation));
   function Ballistic_Peak_Speed_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Pps, Values, Std_Devs, Correlation));
   function Glide_Speed_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Gs, Values, Std_Devs, Correlation));
   function Glide_Range_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Gr, Values, Std_Devs, Correlation));

   function Ballistic_Peak_Deceleration_G_Propagate
     (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is
   begin
      if Settings.Validate (S).Status /= Ok then
         return (Status => Bad_Setting, Argument => Names.To_Bounded_String ("standard_gravity"),
                 others => <>);
      end if;
      return Propagate (F_Pd, Values, Std_Devs, Correlation, Gravity_Of (S).Value, Gravity_Of (S).Std_Dev);
   end Ballistic_Peak_Deceleration_G_Propagate;

   function Ballistic_Coefficient_U (Mass, Drag_Coefficient, Area : Measured) return Uncertain_Result is
     (Ballistic_Coefficient_Propagate (Values_Of ((Mass, Drag_Coefficient, Area)),
                                       Std_Devs_Of ((Mass, Drag_Coefficient, Area))));
   function Ballistic_Entry_Speed_U
     (Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient : Measured)
      return Uncertain_Result is
     (Ballistic_Entry_Speed_Propagate
        (Values_Of ((Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient)),
         Std_Devs_Of ((Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient))));
   function Ballistic_Peak_Deceleration_U (Entry_Speed, Entry_Angle, Scale_Height : Measured) return Uncertain_Result is
     (Ballistic_Peak_Deceleration_Propagate (Values_Of ((Entry_Speed, Entry_Angle, Scale_Height)),
                                             Std_Devs_Of ((Entry_Speed, Entry_Angle, Scale_Height))));
   function Ballistic_Peak_Deceleration_G_U
     (S : Settings_Type; Entry_Speed, Entry_Angle, Scale_Height : Measured) return Uncertain_Result is
     (Ballistic_Peak_Deceleration_G_Propagate (S, Values_Of ((Entry_Speed, Entry_Angle, Scale_Height)),
                                               Std_Devs_Of ((Entry_Speed, Entry_Angle, Scale_Height))));
   function Ballistic_Peak_Density_U (Ballistic_Coefficient, Entry_Angle, Scale_Height : Measured) return Uncertain_Result is
     (Ballistic_Peak_Density_Propagate (Values_Of ((Ballistic_Coefficient, Entry_Angle, Scale_Height)),
                                        Std_Devs_Of ((Ballistic_Coefficient, Entry_Angle, Scale_Height))));
   function Ballistic_Peak_Speed_U (Entry_Speed : Measured) return Uncertain_Result is
     (Ballistic_Peak_Speed_Propagate (Values_Of ((1 => Entry_Speed)), Std_Devs_Of ((1 => Entry_Speed))));
   function Glide_Speed_U (Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank : Measured) return Uncertain_Result is
     (Glide_Speed_Propagate (Values_Of ((Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank)),
                             Std_Devs_Of ((Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank))));
   function Glide_Range_U (Radius, Gravity, Speed, Ld : Measured) return Uncertain_Result is
     (Glide_Range_Propagate (Values_Of ((Radius, Gravity, Speed, Ld)),
                             Std_Devs_Of ((Radius, Gravity, Speed, Ld))));

   function Ballistic_Peak_With_Surface
     (Entry_Speed, Entry_Angle, Surface_Density, Scale_Height, Ballistic_Coefficient : Long_Float)
      return Peak_Result
   is
      function Err (R : Result) return Peak_Result is
        (Status => R.Status, Argument => R.Argument, Reason => R.Reason, others => <>);
   begin
      if not Contains (Non_Negative, Surface_Density) then
         return Err (Fail (Out_Of_Range, "surface_density"));
      end if;
      declare
         Rho_Peak : constant Result := Ballistic_Peak_Density (Ballistic_Coefficient, Entry_Angle, Scale_Height);
      begin
         if Rho_Peak.Status /= Ok then
            return Err (Rho_Peak);
         end if;
         if Rho_Peak.Value <= Surface_Density then
            declare
               A : constant Result := Ballistic_Peak_Deceleration (Entry_Speed, Entry_Angle, Scale_Height);
               Sp : constant Result := Ballistic_Peak_Speed (Entry_Speed);
            begin
               if A.Status /= Ok then
                  return Err (A);
               elsif Sp.Status /= Ok then
                  return Err (Sp);
               end if;
               return (Status => Ok, Reached => True, Density => Rho_Peak.Value, Speed => Sp.Value,
                       Deceleration => A.Value, others => <>);
            end;
         else
            declare
               Sp : constant Result := Ballistic_Entry_Speed
                 (Entry_Speed, Entry_Angle, Surface_Density, Scale_Height, Ballistic_Coefficient);
            begin
               if Sp.Status /= Ok then
                  return Err (Sp);
               end if;
               return (Status => Ok, Reached => False, Density => Surface_Density, Speed => Sp.Value,
                       Deceleration => Surface_Density * Sp.Value * Sp.Value / (2.0 * Ballistic_Coefficient),
                       others => <>);
            end;
         end if;
      end;
   end Ballistic_Peak_With_Surface;

   -------------------------------------------------------------------------------------------
   --  Equations of motion
   -------------------------------------------------------------------------------------------

   function Rates_Of (State : Real_Array; Rho, Beta, Ld, Bank, Mu : Long_Float) return State_Array is
      R : constant Long_Float := State (State'First);
      V : constant Long_Float := State (State'First + 2);
      Ga : constant Long_Float := State (State'First + 3);
      S : constant Long_Float := Sin (Ga);
      C : constant Long_Float := Cos (Ga);
   begin
      return (V * S, V * C / R,
              -Rho * V * V / (2.0 * Beta) - Mu / (R * R) * S,
              Rho * V * Ld * Cos (Bank) / (2.0 * Beta) - (Mu / (R * R * V) - V / R) * C);
   end Rates_Of;

   function Entry_Rates
     (State : Real_Array; Density, Ballistic_Coefficient, Ld, Bank, Mu : Long_Float) return Rates_Result
   is
      function Bad (Arg : String) return Rates_Result is
        (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Arg), others => <>);
   begin
      if State'Length /= 4 then
         return Bad ("state");
      end if;
      if not Contains (Positive_Range, State (State'First))
        or else not Contains (Positive_Range, State (State'First + 2))
        or else not Is_Finite (State (State'First + 3))
      then
         return Bad ("state");
      elsif not Contains (Non_Negative, Density) then
         return Bad ("density");
      elsif not Contains (Positive_Range, Ballistic_Coefficient) then
         return Bad ("ballistic_coefficient");
      elsif not Contains (Non_Negative, Ld) then
         return Bad ("ld");
      elsif not Is_Finite (Bank) then
         return Bad ("bank");
      elsif not Contains (Positive_Range, Mu) then
         return Bad ("mu");
      end if;
      declare
         Out_Rates : constant State_Array := Rates_Of (State, Density, Ballistic_Coefficient, Ld, Bank, Mu);
      begin
         for X of Out_Rates loop
            if not Is_Finite (X) then
               return (Status => Not_Finite, Argument => Names.To_Bounded_String ("state"), others => <>);
            end if;
         end loop;
         return (Status => Ok, Rates => Out_Rates, others => <>);
      end;
   end Entry_Rates;

   function Valid_Model (M : Entry_Model) return String is
     (if not Contains (Positive_Range, M.Mu) then "mu"
      elsif not Contains (Positive_Range, M.Planet_Radius) then "planet_radius"
      elsif not Contains (Non_Negative, M.Surface_Density) then "surface_density"
      elsif not Contains (Positive_Range, M.Scale_Height) then "scale_height"
      elsif not Contains (Positive_Range, M.Ballistic_Coefficient) then "ballistic_coefficient"
      elsif not Contains (Non_Negative, M.Ld) then "ld"
      elsif not Is_Finite (M.Bank) then "bank"
      else "");

   function Density_At (M : Entry_Model; R : Long_Float) return Long_Float is
     (M.Surface_Density * Exp (-(R - M.Planet_Radius) / M.Scale_Height));

   function Model_Rates (M : Entry_Model; S : State_Array) return State_Array is
     (Rates_Of (S, Density_At (M, S (1)), M.Ballistic_Coefficient, M.Ld, M.Bank, M.Mu));

   function Axpy (Y, K : State_Array; H : Long_Float) return State_Array is
     (Y (1) + H * K (1), Y (2) + H * K (2), Y (3) + H * K (3), Y (4) + H * K (4));

   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "The branch count follows the formula table of one function; a split would hide the formula.");
   function Integrate_Entry
     (Model : Entry_Model; Start : Real_Array; Step : Long_Float; Max_Steps : Natural;
      Top_Height : Long_Float; Store_Every : Natural; Path : in out Matrix) return Entry_Outcome
   is
      function Bad (Arg : String; Kind : Status_Kind := Out_Of_Range) return Entry_Outcome is
        (Status => Kind, Argument => Names.To_Bounded_String (Arg), others => <>);
      Bad_Model : constant String := Valid_Model (Model);
      Big_R : constant Long_Float := Model.Planet_Radius;
      Y : State_Array;
      T : Long_Float := 0.0;
      Out_State : Entry_Outcome;

      procedure Record_Peaks is
         Rho : constant Long_Float := Density_At (Model, Y (1));
         Q : constant Long_Float := 0.5 * Rho * Y (3) * Y (3);
         A : constant Long_Float := Q / Model.Ballistic_Coefficient;
      begin
         if A > Out_State.Peak_Deceleration then
            Out_State.Peak_Deceleration := A;
            Out_State.Peak_Deceleration_Height := Y (1) - Big_R;
         end if;
         if Q > Out_State.Peak_Dynamic_Pressure then
            Out_State.Peak_Dynamic_Pressure := Q;
            Out_State.Peak_Dynamic_Pressure_Height := Y (1) - Big_R;
         end if;
      end Record_Peaks;

      procedure Store is
      begin
         if Out_State.Stored < Path'Length (1) then
            declare
               Row : constant Integer := Path'First (1) + Out_State.Stored;
               C0 : constant Integer := Path'First (2);
            begin
               Path (Row, C0) := T;
               Path (Row, C0 + 1) := Y (1);
               Path (Row, C0 + 2) := Y (2);
               Path (Row, C0 + 3) := Y (3);
               Path (Row, C0 + 4) := Y (4);
               Out_State.Stored := Out_State.Stored + 1;
            end;
         end if;
      end Store;
   begin
      if Bad_Model /= "" then
         return Bad (Bad_Model);
      elsif not Contains (Positive_Range, Step) then
         return Bad ("step");
      elsif not Contains (Positive_Range, Top_Height) then
         return Bad ("top_height");
      elsif Max_Steps = 0 then
         return Bad ("max_steps");
      elsif Store_Every = 0 then
         return Bad ("store_every");
      elsif Start'Length /= 4 or else (Path'Length (1) > 0 and then Path'Length (2) < 5) then
         return Bad ((if Start'Length /= 4 then "start" else "path"));
      elsif not Contains (Positive_Range, Start (Start'First))
        or else not Contains (Positive_Range, Start (Start'First + 2))
        or else not Is_Finite (Start (Start'First + 1))
        or else not Is_Finite (Start (Start'First + 3))
      then
         return Bad ("start");
      end if;
      Y := (Start (Start'First), Start (Start'First + 1), Start (Start'First + 2), Start (Start'First + 3));
      Out_State.State := Y;
      Out_State.Peak_Deceleration_Height := Y (1) - Big_R;
      Out_State.Peak_Dynamic_Pressure_Height := Y (1) - Big_R;
      Record_Peaks;
      Store;
      for N in 1 .. Max_Steps loop
         declare
            K1 : constant State_Array := Model_Rates (Model, Y);
            K2 : constant State_Array := Model_Rates (Model, Axpy (Y, K1, 0.5 * Step));
            K3 : constant State_Array := Model_Rates (Model, Axpy (Y, K2, 0.5 * Step));
            K4 : constant State_Array := Model_Rates (Model, Axpy (Y, K3, Step));
         begin
            for I in 1 .. 4 loop
               Y (I) := Y (I) + Step / 6.0 * (K1 (I) + 2.0 * K2 (I) + 2.0 * K3 (I) + K4 (I));
            end loop;
         end;
         T := Long_Float (N) * Step;
         for X of Y loop
            if not Is_Finite (X) then
               return Bad ("state", Not_Finite);
            end if;
         end loop;
         Out_State.Steps := N;
         Out_State.Time := T;
         Out_State.State := Y;
         Record_Peaks;
         if N mod Store_Every = 0 then
            Store;
         end if;
         if Y (1) <= Big_R then
            Out_State.Reason_Of_End := Ground;
            exit;
         end if;
         if Y (1) - Big_R > Top_Height and then Y (4) > 0.0 then
            Out_State.Reason_Of_End := Left_Atmosphere;
            exit;
         end if;
         if Y (3) <= 0.0 then
            return Bad ("start");
         end if;
      end loop;
      return Out_State;
   end Integrate_Entry;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   -------------------------------------------------------------------------------------------
   --  Corridor
   -------------------------------------------------------------------------------------------

   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "The branch count follows the formula table of one function; a split would hide the formula.");
   function Entry_Corridor (Model : Entry_Model; Search : Corridor_Search) return Corridor_Result is
      function Bad (Arg : String; Kind : Status_Kind := Out_Of_Range) return Corridor_Result is
        (Status => Kind, Argument => Names.To_Bounded_String (Arg), others => <>);

      type Probe_Kind is (Exceeds, Skips);
      Empty : Matrix (1 .. 0, 1 .. 5);

      --  Failure of a run (Status /= Ok) is passed on with its argument name.
      procedure Probe (Kind : Probe_Kind; Angle : Long_Float; Flag : out Boolean; Failure : out Corridor_Result) is
         Start : constant Real_Array := (Model.Planet_Radius + Search.Top_Height, 0.0, Search.Entry_Speed, Angle);
         O : constant Entry_Outcome :=
           Integrate_Entry (Model, Start, Search.Step, Search.Max_Steps, Search.Top_Height, 1, Empty);
      begin
         Failure := (others => <>);
         Flag := False;
         if O.Status /= Ok then
            Failure := (Status => O.Status, Argument => O.Argument, Reason => O.Reason, others => <>);
            return;
         end if;
         Flag := (if Kind = Exceeds then O.Peak_Deceleration > Search.Deceleration_Limit
                  else O.Reason_Of_End = Left_Atmosphere);
      end Probe;

      --  pred (a) is false and pred (b) is true; the result is the false side.
      procedure Bisect (Kind : Probe_Kind; First, Second : Long_Float; Value : out Long_Float;
                        Failure : out Corridor_Result) is
         A : Long_Float := First;
         B : Long_Float := Second;
         N : Natural := 0;
         Flag : Boolean;
      begin
         Value := 0.0;
         while abs (A - B) > Search.Tolerance and then N < 200 loop
            declare
               M : constant Long_Float := (A + B) / 2.0;
            begin
               Probe (Kind, M, Flag, Failure);
               if Failure.Status /= Ok then
                  return;
               end if;
               if Flag then
                  B := M;
               else
                  A := M;
               end if;
               N := N + 1;
            end;
         end loop;
         Failure := (others => <>);
         Value := A;
      end Bisect;

      Flag, Flag2 : Boolean;
      Failure : Corridor_Result;
      Steepest, Shallowest : Long_Float;
   begin
      if not Contains (Positive_Range, Search.Tolerance) then
         return Bad ("tolerance");
      elsif not Contains (Positive_Range, Search.Deceleration_Limit) then
         return Bad ("deceleration_limit");
      elsif not Contains (Positive_Range, Search.Entry_Speed) then
         return Bad ("entry_speed");
      elsif not Contains (Entry_Angle_Range, Search.Steep_First)
        or else not Contains (Entry_Angle_Range, Search.Steep_Second)
      then
         return Bad ("steep_bracket");
      elsif not Contains (Entry_Angle_Range, Search.Shallow_First)
        or else not Contains (Entry_Angle_Range, Search.Shallow_Second)
      then
         return Bad ("shallow_bracket");
      end if;
      if Search.Steep_Second >= Search.Steep_First then
         return Bad ("steep_bracket");
      end if;
      Probe (Exceeds, Search.Steep_First, Flag, Failure);
      if Failure.Status /= Ok then
         return Failure;
      end if;
      Probe (Exceeds, Search.Steep_Second, Flag2, Failure);
      if Failure.Status /= Ok then
         return Failure;
      end if;
      if Flag or else not Flag2 then
         return Bad ("steep_bracket");
      end if;
      if Search.Shallow_Second >= Search.Shallow_First then
         return Bad ("shallow_bracket");
      end if;
      Probe (Skips, Search.Shallow_First, Flag, Failure);
      if Failure.Status /= Ok then
         return Failure;
      end if;
      if not Flag then
         return Bad ("shallow_bracket");
      end if;
      Probe (Skips, Search.Shallow_Second, Flag2, Failure);
      if Failure.Status /= Ok then
         return Failure;
      end if;
      if Flag2 then
         return Bad ("shallow_bracket");
      end if;
      Bisect (Exceeds, Search.Steep_First, Search.Steep_Second, Steepest, Failure);
      if Failure.Status /= Ok then
         return Failure;
      end if;
      Bisect (Skips, Search.Shallow_Second, Search.Shallow_First, Shallowest, Failure);
      if Failure.Status /= Ok then
         return Failure;
      end if;
      if Shallowest < Steepest then
         return Bad ("deceleration_limit");
      end if;
      return (Status => Ok, Steepest => Steepest, Shallowest => Shallowest, others => <>);
   end Entry_Corridor;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

end Ricemath_Edl.Entry_Dynamics;
