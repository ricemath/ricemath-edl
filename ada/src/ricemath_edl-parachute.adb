with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Edl.Parachute is

   use Ada.Numerics.Long_Elementary_Functions;

   type Func is (F_Descent, F_Drag_Area, F_Diameter, F_Filling, F_Load, F_Load_G);
   type Range_Kind is (Positive_Only, Unit_Half_Open);
   type Kinds is array (1 .. 5) of Range_Kind;

   N_Inputs : constant array (Func) of Positive := (4, 4, 2, 3, 4, 5);

   Pos : constant Range_Kind := Positive_Only;
   Half : constant Range_Kind := Unit_Half_Open;

   Input_Kinds : constant array (Func) of Kinds :=
     (F_Descent => (others => Pos), F_Drag_Area => (others => Pos),
      F_Diameter => (others => Pos), F_Filling => (others => Pos),
      F_Load => (Pos, Pos, Pos, Half, Pos), F_Load_G => (Pos, Pos, Pos, Half, Pos));

   type Name_Table is array (1 .. 5) of access constant String;
   S_Mass : aliased constant String := "mass";
   S_Gravity : aliased constant String := "gravity";
   S_Density : aliased constant String := "density";
   S_Drag_Area : aliased constant String := "drag_area";
   S_Rate : aliased constant String := "rate";
   S_Cd : aliased constant String := "drag_coefficient";
   S_N : aliased constant String := "fill_constant";
   S_D0 : aliased constant String := "nominal_diameter";
   S_Speed : aliased constant String := "speed";
   S_Q : aliased constant String := "dynamic_pressure";
   S_Cx : aliased constant String := "opening_load_factor";
   S_X1 : aliased constant String := "load_reduction_factor";

   Input_Names : constant array (Func) of Name_Table :=
     (F_Descent => (S_Mass'Access, S_Gravity'Access, S_Density'Access, S_Drag_Area'Access, null),
      F_Drag_Area => (S_Mass'Access, S_Gravity'Access, S_Density'Access, S_Rate'Access, null),
      F_Diameter => (S_Drag_Area'Access, S_Cd'Access, null, null, null),
      F_Filling => (S_N'Access, S_D0'Access, S_Speed'Access, null, null),
      F_Load => (S_Q'Access, S_Drag_Area'Access, S_Cx'Access, S_X1'Access, null),
      F_Load_G => (S_Q'Access, S_Drag_Area'Access, S_Cx'Access, S_X1'Access, S_Mass'Access));

   function Is_Finite (V : Long_Float) return Boolean is
     (V = V and then V in -Long_Float'Last .. Long_Float'Last);

   function Fail (Kind : Status_Kind; Arg : String; Reason : String := "") return Result is
     (Status => Kind, Value => 0.0, Argument => Names.To_Bounded_String (Arg),
      Reason => Names.To_Bounded_String (Reason));

   function In_Range (V : Long_Float; K : Range_Kind) return Boolean is
     (Is_Finite (V) and then V > 0.0 and then (K = Positive_Only or else V <= 1.0));

   --  The formulas. G gets the partial derivatives. Err is Ok or the failing status.
   procedure Core
     (F : Func; V : Real_Array; Value : out Long_Float; G : out Real_Array;
      Err : out Status_Kind; Arg : out Names.Bounded_String)
   is
      A : Long_Float;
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
         if not In_Range (V (V'First + I - 1), Input_Kinds (F) (I)) then
            Err := Out_Of_Range;
            Arg := Names.To_Bounded_String (Input_Names (F) (I).all);
            return;
         end if;
      end loop;
      declare
         X : constant Real_Array (1 .. N_Inputs (F)) := V;
      begin
         case F is
            when F_Descent =>
               A := Sqrt (2.0 * X (1) * X (2) / (X (3) * X (4)));
               Value := A;
               G (1 .. 4) := (A / (2.0 * X (1)), A / (2.0 * X (2)), -A / (2.0 * X (3)),
                              -A / (2.0 * X (4)));
            when F_Drag_Area =>
               A := 2.0 * X (1) * X (2) / (X (3) * X (4) * X (4));
               Value := A;
               G (1 .. 4) := (A / X (1), A / X (2), -A / X (3), -2.0 * A / X (4));
            when F_Diameter =>
               A := Sqrt (4.0 * X (1) / (Ada.Numerics.Pi * X (2)));
               Value := A;
               G (1 .. 2) := (A / (2.0 * X (1)), -A / (2.0 * X (2)));
            when F_Filling =>
               A := X (1) * X (2) / X (3);
               Value := A;
               G (1 .. 3) := (A / X (1), A / X (2), -A / X (3));
            when F_Load | F_Load_G =>
               A := X (1) * X (2) * X (3) * X (4);
               Value := A;
               G (1 .. 4) := (A / X (1), A / X (2), A / X (3), A / X (4));
               if F = F_Load_G then
                  Value := A / X (5);
                  G (1 .. 4) := (G (1) / X (5), G (2) / X (5), G (3) / X (5), G (4) / X (5));
                  G (5) := -Value / X (5);
               end if;
         end case;
      end;
      if not Is_Finite (Value) then
         Err := Not_Finite;
         Arg := Names.To_Bounded_String (Input_Names (F) (1).all);
      end if;
   end Core;

   function Plain (F : Func; V : Real_Array; Divisor : Long_Float := 1.0) return Result is
      Value : Long_Float;
      G : Real_Array (1 .. 5);
      Err : Status_Kind;
      Arg : Names.Bounded_String;
   begin
      Core (F, V, Value, G, Err, Arg);
      if Err /= Ok then
         return (Status => Err, Value => 0.0, Argument => Arg, Reason => Names.Null_Bounded_String);
      end if;
      return (Status => Ok, Value => Value / Divisor, others => <>);
   end Plain;

   function Descent_Rate (Mass, Gravity, Density, Drag_Area : Long_Float) return Result is
     (Plain (F_Descent, (Mass, Gravity, Density, Drag_Area)));
   function Drag_Area_For_Rate (Mass, Gravity, Density, Rate : Long_Float) return Result is
     (Plain (F_Drag_Area, (Mass, Gravity, Density, Rate)));
   function Canopy_Diameter (Drag_Area, Drag_Coefficient : Long_Float) return Result is
     (Plain (F_Diameter, (Drag_Area, Drag_Coefficient)));
   function Filling_Time (Fill_Constant, Nominal_Diameter, Speed : Long_Float) return Result is
     (Plain (F_Filling, (Fill_Constant, Nominal_Diameter, Speed)));
   function Opening_Load
     (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor : Long_Float)
      return Result is
     (Plain (F_Load, (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor)));

   function Gravity_Of (S : Settings.Settings_Type) return Long_Float is
      Found : Boolean;
   begin
      return Settings.Get (S, "standard_gravity", Found).Value;
   end Gravity_Of;

   function Opening_Load_G_With
     (S : Settings.Settings_Type;
      Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass : Long_Float)
      return Result
   is
      Check : constant Result := Settings.Validate (S);
   begin
      if Check.Status /= Ok then
         return Fail (Bad_Setting, "standard_gravity");
      end if;
      return Plain (F_Load_G, (Dynamic_Pressure, Drag_Area, Opening_Load_Factor,
                               Load_Reduction_Factor, Mass), Gravity_Of (S));
   end Opening_Load_G_With;

   function Opening_Load_G
     (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass : Long_Float)
      return Result is
     (Opening_Load_G_With (Settings.Default, Dynamic_Pressure, Drag_Area, Opening_Load_Factor,
                           Load_Reduction_Factor, Mass));

   function Propagate
     (F : Func; Values, Std_Devs : Real_Array; Correlation : Matrix;
      Setting_Term : Long_Float := 0.0; Divisor : Long_Float := 1.0) return Uncertain_Result
   is
      N : constant Positive := N_Inputs (F);
      Value : Long_Float;
      G : Real_Array (1 .. 5);
      Err : Status_Kind;
      Arg : Names.Bounded_String;
      R : Uncertain_Result;
      Var : Long_Float := 0.0;
      Use_Corr : constant Boolean := Correlation'Length (1) /= 1 or else Correlation'Length (2) /= 1
        or else N = 1;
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
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               R_Ij : constant Long_Float :=
                 (if I = J then 1.0
                  elsif Use_Corr then Correlation (Correlation'First (1) + I - 1,
                                                   Correlation'First (2) + J - 1)
                  else 0.0);
            begin
               Var := Var + G (I) * G (J) * Std_Devs (Std_Devs'First + I - 1)
                 * Std_Devs (Std_Devs'First + J - 1) * R_Ij;
            end;
         end loop;
      end loop;
      Var := Var + Setting_Term ** 2;
      R.Value := Value / Divisor;
      R.Std_Dev := Sqrt (Long_Float'Max (Var, 0.0)) / Divisor;
      R.Gradient (1 .. N) := G (1 .. N);
      if Divisor /= 1.0 then
         R.Gradient (1 .. N) := (for I in 1 .. N => G (I) / Divisor);
      end if;
      for I in 1 .. N loop
         declare
            V : constant Long_Float := Values (Values'First + I - 1);
            U : constant Long_Float := Std_Devs (Std_Devs'First + I - 1);
         begin
            if V - 2.0 * U <= 0.0 or else (Input_Kinds (F) (I) = Unit_Half_Open and then V + 2.0 * U > 1.0)
            then
               R.Warning := Near_Limit;
               R.Argument := Names.To_Bounded_String (Input_Names (F) (I).all);
            end if;
         end;
      end loop;
      return R;
   end Propagate;

   function Descent_Rate_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is (Propagate (F_Descent, Values, Std_Devs, Correlation));
   function Drag_Area_For_Rate_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is (Propagate (F_Drag_Area, Values, Std_Devs, Correlation));
   function Canopy_Diameter_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is (Propagate (F_Diameter, Values, Std_Devs, Correlation));
   function Filling_Time_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is (Propagate (F_Filling, Values, Std_Devs, Correlation));
   function Opening_Load_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is (Propagate (F_Load, Values, Std_Devs, Correlation));

   function Opening_Load_G_Propagate
     (S : Settings.Settings_Type;
      Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result
   is
      Check : constant Result := Settings.Validate (S);
      Found : Boolean;
      G0 : constant Settings.Entry_Value := Settings.Get (S, "standard_gravity", Found);
      Plain_R : Result;
   begin
      if Check.Status /= Ok then
         return (Status => Bad_Setting, Argument => Names.To_Bounded_String ("standard_gravity"),
                 others => <>);
      end if;
      Plain_R := Plain (F_Load_G, Values);
      --  d(value / g0) / d(g0) = -value / g0^2, with value = the result of the load / mass.
      return Propagate (F_Load_G, Values, Std_Devs, Correlation,
                        Setting_Term => (if Plain_R.Status = Ok
                                         then Plain_R.Value / (G0.Value ** 2) * G0.Std_Dev else 0.0),
                        Divisor => G0.Value);
   end Opening_Load_G_Propagate;

   function Descent_Rate_U (Mass, Gravity, Density, Drag_Area : Measured) return Uncertain_Result is
     (Descent_Rate_Propagate (Values_Of ((Mass, Gravity, Density, Drag_Area)),
                              Std_Devs_Of ((Mass, Gravity, Density, Drag_Area))));
   function Drag_Area_For_Rate_U (Mass, Gravity, Density, Rate : Measured) return Uncertain_Result is
     (Drag_Area_For_Rate_Propagate (Values_Of ((Mass, Gravity, Density, Rate)),
                                    Std_Devs_Of ((Mass, Gravity, Density, Rate))));
   function Canopy_Diameter_U (Drag_Area, Drag_Coefficient : Measured) return Uncertain_Result is
     (Canopy_Diameter_Propagate (Values_Of ((Drag_Area, Drag_Coefficient)),
                                 Std_Devs_Of ((Drag_Area, Drag_Coefficient))));
   function Filling_Time_U (Fill_Constant, Nominal_Diameter, Speed : Measured) return Uncertain_Result is
     (Filling_Time_Propagate (Values_Of ((Fill_Constant, Nominal_Diameter, Speed)),
                              Std_Devs_Of ((Fill_Constant, Nominal_Diameter, Speed))));
   function Opening_Load_U
     (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor : Measured)
      return Uncertain_Result is
     (Opening_Load_Propagate
        (Values_Of ((Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor)),
         Std_Devs_Of ((Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor))));
   function Opening_Load_G_U
     (S : Settings.Settings_Type;
      Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass : Measured)
      return Uncertain_Result is
     (Opening_Load_G_Propagate
        (S, Values_Of ((Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass)),
         Std_Devs_Of ((Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass))));

   function Within_Deployment_Limits
     (Mach, Dynamic_Pressure : Long_Float; Limits : Deployment_Limits) return Limit_Check
   is
      function Bad (V : Long_Float) return Boolean is (not Is_Finite (V) or else V < 0.0);
      function Fail (Arg : String) return Limit_Check is
        (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Arg), others => <>);
   begin
      if Bad (Mach) then
         return Fail ("mach");
      elsif Bad (Dynamic_Pressure) then
         return Fail ("dynamic_pressure");
      elsif Bad (Limits.Mach_Min) or else Bad (Limits.Mach_Max)
        or else Bad (Limits.Dynamic_Pressure_Min) or else Bad (Limits.Dynamic_Pressure_Max)
        or else Limits.Mach_Min > Limits.Mach_Max
        or else Limits.Dynamic_Pressure_Min > Limits.Dynamic_Pressure_Max
      then
         return Fail ("limits");
      end if;
      return (Status => Ok, Mach_Min => Mach >= Limits.Mach_Min, Mach_Max => Mach <= Limits.Mach_Max,
              Dynamic_Pressure_Min => Dynamic_Pressure >= Limits.Dynamic_Pressure_Min,
              Dynamic_Pressure_Max => Dynamic_Pressure <= Limits.Dynamic_Pressure_Max,
              others => <>);
   end Within_Deployment_Limits;

   function Wind_Drift
     (Layer_Heights, Descent_Rates, Wind_East, Wind_North : Real_Array) return Wind_Drift_Result
   is
      Len : constant Natural := Layer_Heights'Length;
      E, N, T : Long_Float := 0.0;
      function Fail (Arg : String) return Wind_Drift_Result is
        (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Arg), others => <>);
   begin
      if Len = 0 or else Descent_Rates'Length /= Len or else Wind_East'Length /= Len
        or else Wind_North'Length /= Len
      then
         return Fail ("layers");
      end if;
      for I in 0 .. Len - 1 loop
         if not Is_Finite (Layer_Heights (Layer_Heights'First + I)) or else Layer_Heights (Layer_Heights'First + I) <= 0.0 then
            return Fail ("layer_heights");
         elsif not Is_Finite (Descent_Rates (Descent_Rates'First + I)) or else Descent_Rates (Descent_Rates'First + I) <= 0.0 then
            return Fail ("descent_rates");
         elsif not Is_Finite (Wind_East (Wind_East'First + I)) then
            return Fail ("wind_east");
         elsif not Is_Finite (Wind_North (Wind_North'First + I)) then
            return Fail ("wind_north");
         end if;
      end loop;
      for I in 0 .. Len - 1 loop
         declare
            Dt : constant Long_Float := Layer_Heights (Layer_Heights'First + I) / Descent_Rates (Descent_Rates'First + I);
         begin
            E := E + Wind_East (Wind_East'First + I) * Dt;
            N := N + Wind_North (Wind_North'First + I) * Dt;
            T := T + Dt;
         end;
      end loop;
      if not Is_Finite (E) then
         return Fail ("wind_east");
      elsif not Is_Finite (N) then
         return Fail ("wind_north");
      elsif not Is_Finite (T) then
         return Fail ("layer_heights");
      end if;
      return (Status => Ok, East => E, North => N, Time => T, others => <>);
   end Wind_Drift;

   function Landing_Ellipse (Covariance : Matrix; K : Long_Float) return Ellipse_Result is
      Tol : constant Long_Float := 1.0E-9;
      function Fail (Arg : String) return Ellipse_Result is
        (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Arg), others => <>);
   begin
      if not Is_Finite (K) or else K <= 0.0 then
         return Fail ("k");
      end if;
      if Covariance'Length (1) /= 2 or else Covariance'Length (2) /= 2 then
         return Fail ("covariance");
      end if;
      declare
         R1 : constant Integer := Covariance'First (1);
         C1 : constant Integer := Covariance'First (2);
         A : constant Long_Float := Covariance (R1, C1);
         B : constant Long_Float := Covariance (R1, C1 + 1);
         C : constant Long_Float := Covariance (R1 + 1, C1);
         D : constant Long_Float := Covariance (R1 + 1, C1 + 1);
      begin
         if not (Is_Finite (A) and then Is_Finite (B) and then Is_Finite (C) and then Is_Finite (D)) then
            return Fail ("covariance");
         end if;
         declare
            Scale : constant Long_Float := Long_Float'Max (Long_Float'Max (abs A, abs D), abs B);
            Mid : constant Long_Float := (A + D) / 2.0;
            Rad : Long_Float;
            L1, L2, Share : Long_Float;
         begin
            if abs (B - C) > Tol * Scale or else A < 0.0 or else D < 0.0
              or else A * D - B * C < -Tol * Scale * Scale
            then
               return Fail ("covariance");
            end if;
            Rad := Sqrt (((A - D) / 2.0) ** 2 + B * B);
            L1 := Mid + Rad;
            L2 := Long_Float'Max (Mid - Rad, 0.0);
            Share := 1.0 - Exp (-K * K / 2.0);
            if not Is_Finite (Share) then
               return Fail ("k");
            end if;
            return (Status => Ok, Major => K * Sqrt (L1), Minor => K * Sqrt (L2),
                    Angle => (if B = 0.0 and then A = D then 0.0 else Arctan (2.0 * B, A - D) / 2.0), Share_Inside => Share, others => <>);
         end;
      end;
   end Landing_Ellipse;

end Ricemath_Edl.Parachute;
