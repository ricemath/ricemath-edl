with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Edl.Heating_Data;

package body Ricemath_Edl.Heating is

   use Ada.Numerics.Long_Elementary_Functions;

   type Func is (F_Conv, F_Conv_H, F_Grad, F_FR, F_Venus, F_Eq, F_Mass, F_Rec, F_Stand);

   N_In : constant array (Func) of Positive := [3, 4, 4, 10, 3, 2, 2, 3, 3];

   --  The names of the inputs, in the order of the plain call, separated by commas.
   function Name_List (F : Func) return String is
     (case F is
         when F_Conv => "density,speed,nose_radius",
         when F_Conv_H => "stagnation_pressure,nose_radius,stagnation_enthalpy,wall_enthalpy",
         when F_Grad => "nose_radius,p_e,p_inf,rho_e",
         when F_FR => "rho_e,mu_e,rho_w,mu_w,h_e,h_w,h_dissociation,prandtl,lewis,velocity_gradient",
         when F_Venus => "density,speed,nose_radius",
         when F_Eq => "heat_flux,emissivity",
         when F_Mass => "heat_load,effective_heat_of_ablation",
         when F_Rec => "heat_load,effective_heat_of_ablation,density",
         when F_Stand => "mach,a,b");

   function Input_Name (F : Func; I : Positive) return String is
      L : constant String := Name_List (F);
      First : Positive := L'First;
      Count : Positive := 1;
   begin
      for P in L'Range loop
         if L (P) = ',' then
            if Count = I then
               return L (First .. P - 1);
            end if;
            Count := Count + 1;
            First := P + 1;
         end if;
      end loop;
      return L (First .. L'Last);
   end Input_Name;

   function Name_Array_Of (F : Func) return Name_Array is
      A : Name_Array (1 .. N_In (F));
   begin
      for I in A'Range loop
         A (I) := Names.To_Bounded_String (Input_Name (F, I));
      end loop;
      return A;
   end Name_Array_Of;

   --  Ranges of the inputs.
   type Interval is record
      Lo, Hi : Long_Float;
      Lo_Closed, Hi_Closed : Boolean;
   end record;
   type Interval_Array is array (Positive range <>) of Interval;

   Big : constant Long_Float := Long_Float'Last;
   Pos : constant Interval := (0.0, Big, False, True);
   Non_Neg : constant Interval := (0.0, Big, True, True);
   Anything : constant Interval := (-Big, Big, True, True);
   Above_One : constant Interval := (1.0, Big, False, True);
   Emissivity_Range : constant Interval := (0.0, 1.0, False, True);

   --  One standard atmosphere in pascal (exact).
   Atm : constant Long_Float := 101325.0;
   Sum_Tolerance : constant Long_Float := 1.0E-9;
   Step_Fraction : constant Long_Float := 0.01;

   function Inside (V : Long_Float; I : Interval) return Boolean is
     (Is_Finite (V) and then (if I.Lo_Closed then V >= I.Lo else V > I.Lo)
      and then (if I.Hi_Closed then V <= I.Hi else V < I.Hi));

   function Sq (X : Long_Float) return Long_Float is (X * X);

   type Coef is record
      V, Sd : Long_Float := 0.0;
   end record;

   type Branch_Kind is (Auto, High, Low);

   --  The set (or the settings) of a call, read once.
   type Ctx is record
      Status : Status_Kind := Ok;
      Arg : Names.Bounded_String := Names.Null_Bounded_String;
      K : Coef;
      Enthalpy : Boolean := False;
      C, Ep, Ew, Ee, El : Coef;
      A_H, B_H, A_L, B_L, Er, Es : Coef;
      Seam, V_Max, R_Min, R_Max : Long_Float := 0.0;
      Branch : Branch_Kind := Auto;
   end record;

   function Starts (S, Head : String) return Boolean is
     (S'Length >= Head'Length and then S (S'First .. S'First + Head'Length - 1) = Head);

   function Find (Set, Name : String) return Coef is
   begin
      for R of Heating_Data.Table loop
         if R.Set.all = Set and then R.Name.all = Name then
            return (R.Value, R.Std_Dev);
         end if;
      end loop;
      return (0.0, 0.0);
   end Find;

   function Bad_Set (Arg : String := "set_key") return Ctx is
     ((Status => Bad_Setting, Arg => Names.To_Bounded_String (Arg), others => <>));

   function Make_Ctx (F : Func; Key : String) return Ctx is
      C : Ctx;
   begin
      case F is
         when F_Conv | F_Conv_H =>
            if Key = Sutton_Graves_Mars then
               C.K := Find (Key, "coefficient");
            elsif Starts (Key, "tr_r376_") and then Find (Key, "coefficient").V > 0.0 then
               C.K := Find (Key, "coefficient");
               C.Enthalpy := True;
            else
               return Bad_Set;
            end if;
         when F_FR =>
            if Key /= Fay_Riddell_1958 then
               return Bad_Set;
            end if;
            C.C := Find (Key, "coefficient");
            C.Ep := Find (Key, "prandtl_exponent");
            C.Ew := Find (Key, "wall_exponent");
            C.Ee := Find (Key, "edge_exponent");
            C.El := Find (Key, "lewis_exponent");
         when F_Venus =>
            if Key /= Venus_Radiative then
               return Bad_Set;
            end if;
            C.A_H := Find (Key, "a_high");
            C.B_H := Find (Key, "b_high");
            C.A_L := Find (Key, "a_low");
            C.B_L := Find (Key, "b_low");
            C.Er := Find (Key, "density_exponent");
            C.Es := Find (Key, "radius_exponent");
            C.Seam := Find (Key, "seam_speed").V;
            C.V_Max := Find (Key, "valid_max.speed").V;
            C.R_Min := Find (Key, "valid_min.nose_radius").V;
            C.R_Max := Find (Key, "valid_max.nose_radius").V;
         when others =>
            null;
      end case;
      return C;
   end Make_Ctx;

   Sigma_Key : constant String := "constants.stefan_boltzmann_constant";

   function Eq_Ctx (S : Settings.Settings_Type) return Ctx is
      Found : Boolean;
      C : Ctx;
   begin
      if Settings.Validate (S).Status /= Ok then
         return Bad_Set (Sigma_Key);
      end if;
      declare
         E : constant Settings.Entry_Value := Settings.Get (S, Sigma_Key, Found);
      begin
         if not Found then
            return Bad_Set (Sigma_Key);
         end if;
         C.K := (E.Value, E.Std_Dev);
      end;
      return C;
   end Eq_Ctx;

   function Coef_Ok (X : Coef) return Boolean is
     (Is_Finite (X.V) and then Is_Finite (X.Sd) and then X.Sd >= 0.0);

   function Ranges (F : Func; C : Ctx) return Interval_Array is
     (case F is
         when F_Conv => [Pos, Pos, Pos],
         when F_Conv_H => [Pos, Pos, Pos, Non_Neg],
         when F_Grad => [Pos, Pos, Non_Neg, Pos],
         when F_FR => [Pos, Pos, Pos, Pos, Pos, Non_Neg, Non_Neg, Pos, Pos, Pos],
         when F_Venus => [Pos, (0.0, C.V_Max, False, True), (C.R_Min, C.R_Max, True, True)],
         when F_Eq => [Pos, Emissivity_Range],
         when F_Mass => [Pos, Pos],
         when F_Rec => [Pos, Pos, Pos],
         when F_Stand => [Above_One, Pos, Anything]);

   --  An input that must be above another input (index in the same call), 0 for none.
   function Above (F : Func; I : Positive) return Natural is
     (case F is
         when F_Conv_H => (if I = 3 then 4 else 0),
         when F_Grad => (if I = 2 then 3 else 0),
         when F_FR => (if I = 5 then 6 else 0),
         when others => 0);

   type Core_Out is record
      Status : Status_Kind := Ok;
      Arg : Names.Bounded_String := Names.Null_Bounded_String;
      Value, Extra : Long_Float := 0.0;
      G : Real_Array (1 .. Max_Gradient) := (others => 0.0);
   end record;

   function Fail (Kind : Status_Kind; Arg : String) return Core_Out is
     ((Status => Kind, Arg => Names.To_Bounded_String (Arg), others => <>));

   --  The formulas of src/heating.rs. G gets the partial derivatives; Extra the variance of the set.
   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "The branch count follows the formula table of one function; a split would hide the formula.");
   function Core (F : Func; C : Ctx; V : Real_Array) return Core_Out is
      N : constant Positive := N_In (F);
      X : constant Real_Array (1 .. N) := V;
      R : Core_Out;
      Rg : constant Interval_Array := Ranges (F, C);
      Q : Long_Float;
   begin
      if C.Status /= Ok then
         return (Status => C.Status, Arg => C.Arg, others => <>);
      end if;
      if V'Length /= N then
         return Fail (Out_Of_Range, "values");
      end if;
      for I in 1 .. N loop
         if not Inside (X (I), Rg (I)) then
            return Fail (Out_Of_Range, Input_Name (F, I));
         end if;
      end loop;
      for I in 1 .. N loop
         if Above (F, I) /= 0 and then not (X (I) > X (Above (F, I))) then
            return Fail (Out_Of_Range, Input_Name (F, I));
         end if;
      end loop;
      case F is
         when F_Conv =>
            declare
               Div : constant Long_Float := (if C.Enthalpy then 2.0 * Sqrt (Atm) else 1.0);
               K : constant Coef := (C.K.V / Div, C.K.Sd / Div);
            begin
               if not (Inside (K.V, Pos) and then Coef_Ok (K)) then
                  return Fail (Bad_Setting, "coefficient");
               end if;
               Q := K.V * Sqrt (X (1) / X (3)) * X (2) * X (2) * X (2);
               R.Value := Q;
               R.Arg := Names.To_Bounded_String ("speed");
               R.Extra := Sq (Q / K.V * K.Sd);
               R.G (1 .. 3) := [Q / (2.0 * X (1)), 3.0 * Q / X (2), -Q / (2.0 * X (3))];
            end;
         when F_Conv_H =>
            if not C.Enthalpy then
               return Fail (Out_Of_Range, "set");
            end if;
            if not (Inside (C.K.V, Pos) and then Coef_Ok (C.K)) then
               return Fail (Bad_Setting, "coefficient");
            end if;
            declare
               Fac : constant Long_Float := C.K.V * Sqrt (X (1) / Atm / X (2));
            begin
               Q := Fac * (X (3) - X (4));
               R.Value := Q;
               R.Arg := Names.To_Bounded_String ("stagnation_pressure");
               R.Extra := Sq (Q / C.K.V * C.K.Sd);
               R.G (1 .. 4) := [Q / (2.0 * X (1)), -Q / (2.0 * X (2)), Fac, -Fac];
            end;
         when F_Grad =>
            declare
               G : constant Long_Float := Sqrt (2.0 * (X (2) - X (3)) / X (4)) / X (1);
               D : constant Long_Float := G / (2.0 * (X (2) - X (3)));
            begin
               R.Value := G;
               R.Arg := Names.To_Bounded_String ("p_e");
               R.G (1 .. 4) := [-G / X (1), D, -D, -G / (2.0 * X (4))];
            end;
         when F_FR =>
            if not (Coef_Ok (C.C) and then Coef_Ok (C.Ep) and then Coef_Ok (C.Ew)
                    and then Coef_Ok (C.Ee) and then Coef_Ok (C.El))
            then
               return Fail (Bad_Setting, "fay_riddell");
            end if;
            if C.C.V <= 0.0 then
               return Fail (Bad_Setting, "coefficient");
            end if;
            declare
               Le_Pow : constant Long_Float := X (9) ** C.El.V;
               Bracket : constant Long_Float := 1.0 + (Le_Pow - 1.0) * X (7) / X (5);
               Wall : constant Long_Float := X (3) * X (4);
               Edge : constant Long_Float := X (1) * X (2);
               Dh : constant Long_Float := X (5) - X (6);
               D_Le : constant Long_Float := C.El.V * X (9) ** (C.El.V - 1.0) * X (7) / X (5);
               D_Exp : constant Long_Float := Log (X (9)) * Le_Pow * X (7) / X (5);
            begin
               if not (Is_Finite (Bracket) and then Bracket > 0.0) then
                  return Fail (Not_Finite, "lewis");
               end if;
               Q := C.C.V * X (8) ** C.Ep.V * Wall ** C.Ew.V * Edge ** C.Ee.V * Bracket * Dh * Sqrt (X (10));
               R.Value := Q;
               R.Arg := Names.To_Bounded_String ("rho_e");
               R.G := [C.Ee.V * Q / X (1), C.Ee.V * Q / X (2), C.Ew.V * Q / X (3), C.Ew.V * Q / X (4),
                       Q / Dh - Q / Bracket * (Le_Pow - 1.0) * X (7) / (X (5) * X (5)),
                       -Q / Dh, Q / Bracket * (Le_Pow - 1.0) / X (5), C.Ep.V * Q / X (8),
                       Q / Bracket * D_Le, Q / (2.0 * X (10))];
               R.Extra := Sq (Q / C.C.V * C.C.Sd) + Sq (Q * Log (X (8)) * C.Ep.Sd)
                 + Sq (Q * Log (Wall) * C.Ew.Sd) + Sq (Q * Log (Edge) * C.Ee.Sd)
                 + Sq (Q / Bracket * D_Exp * C.El.Sd);
            end;
         when F_Venus =>
            declare
               Use_High : constant Boolean :=
                 (case C.Branch is when Auto => X (2) >= C.Seam, when High => True, when Low => False);
               A : constant Coef := (if Use_High then C.A_H else C.A_L);
               B : constant Coef := (if Use_High then C.B_H else C.B_L);
            begin
               if not (Coef_Ok (A) and then Coef_Ok (B) and then Coef_Ok (C.Er) and then Coef_Ok (C.Es)) then
                  return Fail (Bad_Setting, "venus_radiative");
               end if;
               if A.V <= 0.0 then
                  return Fail (Bad_Setting, "coefficient");
               end if;
               Q := A.V * X (2) ** B.V * X (1) ** C.Er.V * X (3) ** C.Es.V;
               R.Value := Q;
               R.Arg := Names.To_Bounded_String ("speed");
               R.Extra := Sq (Q / A.V * A.Sd) + Sq (Q * Log (X (2)) * B.Sd) + Sq (Q * Log (X (1)) * C.Er.Sd)
                 + Sq (Q * Log (X (3)) * C.Es.Sd);
               R.G (1 .. 3) := [C.Er.V * Q / X (1), B.V * Q / X (2), C.Es.V * Q / X (3)];
            end;
         when F_Eq =>
            if not (Inside (C.K.V, Pos) and then Coef_Ok (C.K)) then
               return Fail (Bad_Setting, Sigma_Key);
            end if;
            declare
               T : constant Long_Float := Sqrt (Sqrt (X (1) / (X (2) * C.K.V)));
            begin
               R.Value := T;
               R.Arg := Names.To_Bounded_String ("heat_flux");
               R.Extra := Sq (T / (4.0 * C.K.V) * C.K.Sd);
               R.G (1 .. 2) := [T / (4.0 * X (1)), -T / (4.0 * X (2))];
            end;
         when F_Mass =>
            R.Value := X (1) / X (2);
            R.Arg := Names.To_Bounded_String ("heat_load");
            R.G (1 .. 2) := [1.0 / X (2), -R.Value / X (2)];
         when F_Rec =>
            declare
               M : constant Long_Float := X (1) / X (2);
               S : constant Long_Float := M / X (3);
            begin
               R.Value := S;
               R.Arg := Names.To_Bounded_String ("heat_load");
               R.G (1 .. 3) := [1.0 / X (2) / X (3), -M / X (2) / X (3), -S / X (3)];
            end;
         when F_Stand =>
            declare
               M2 : constant Long_Float := X (1) * X (1);
               S : constant Long_Float := X (2) * Exp (X (3) / M2);
            begin
               R.Value := S;
               R.Arg := Names.To_Bounded_String ("b");
               R.G (1 .. 3) := [-2.0 * X (3) * S / (M2 * X (1)), S / X (2), S / M2];
            end;
      end case;
      if not Is_Finite (R.Value) then
         return (Status => Not_Finite, Arg => R.Arg, others => <>);
      end if;
      R.Arg := Names.Null_Bounded_String;
      return R;
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Fail (Not_Finite, Input_Name (F, 1));
   end Core;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Plain (F : Func; C : Ctx; V : Real_Array) return Result is
      O : constant Core_Out := Core (F, C, V);
   begin
      if O.Status /= Ok then
         return (Status => O.Status, Argument => O.Arg, others => <>);
      end if;
      return (Status => Ok, Value => O.Value, others => <>);
   end Plain;

   function Propagate
     (F : Func; C : Ctx; Values, Std_Devs : Real_Array; Correlation : Matrix) return Uncertain_Result
   is
      N : constant Positive := N_In (F);
      O : constant Core_Out := Core (F, C, Values);
      Rg : constant Interval_Array := Ranges (F, C);
      Closed : constant Flag_Array (1 .. N) := [others => True];
   begin
      if O.Status /= Ok then
         return (Status => O.Status, Argument => O.Arg, Count => N, others => <>);
      end if;
      for I in 1 .. N loop
         if not Is_Finite (O.G (I)) then
            return (Status => Unavailable, Argument => Names.To_Bounded_String (Input_Name (F, I)),
                    Count => N, others => <>);
         end if;
      end loop;
      declare
         R : Uncertain_Result :=
           Finish (O.Value, O.G (1 .. N), Values, Std_Devs, Correlation, O.Extra, Name_Array_Of (F), Closed);
      begin
         if R.Status = Ok then
            --  The warning follows the ranges of the inputs, not only the lower limit 0.
            R.Warning := None;
            R.Argument := Names.Null_Bounded_String;
            for I in 1 .. N loop
               declare
                  V : constant Long_Float := Values (Values'First + I - 1);
                  U : constant Long_Float := Std_Devs (Std_Devs'First + I - 1);
               begin
                  if R.Warning = None
                    and then not (Inside (V - 2.0 * U, Rg (I)) and then Inside (V + 2.0 * U, Rg (I)))
                  then
                     R.Warning := Near_Limit;
                     R.Argument := Names.To_Bounded_String (Input_Name (F, I));
                  end if;
               end;
            end loop;
         end if;
         return R;
      end;
   end Propagate;

   --  Convective forms.
   function Convective_Heat_Flux
     (Density, Speed, Nose_Radius : Long_Float; Set_Key : String) return Result is
     (Plain (F_Conv, Make_Ctx (F_Conv, Set_Key), [Density, Speed, Nose_Radius]));
   function Convective_Heat_Flux_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is
     (Propagate (F_Conv, Make_Ctx (F_Conv, Set_Key), Values, Std_Devs, Correlation));
   function Convective_Heat_Flux_U
     (Set_Key : String; Density, Speed, Nose_Radius : Measured) return Uncertain_Result is
     (Convective_Heat_Flux_Propagate
        (Set_Key, Values_Of ([Density, Speed, Nose_Radius]), Std_Devs_Of ([Density, Speed, Nose_Radius])));

   function Convective_Heat_Flux_Enthalpy
     (Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy : Long_Float;
      Set_Key : String) return Result is
     (Plain (F_Conv_H, Make_Ctx (F_Conv_H, Set_Key),
             [Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy]));
   function Convective_Heat_Flux_Enthalpy_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is
     (Propagate (F_Conv_H, Make_Ctx (F_Conv_H, Set_Key), Values, Std_Devs, Correlation));
   function Convective_Heat_Flux_Enthalpy_U
     (Set_Key : String; Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy : Measured)
      return Uncertain_Result is
     (Convective_Heat_Flux_Enthalpy_Propagate
        (Set_Key,
         Values_Of ([Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy]),
         Std_Devs_Of ([Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy])));

   --  Newtonian velocity gradient.
   function Newtonian_Velocity_Gradient (Nose_Radius, P_E, P_Inf, Rho_E : Long_Float) return Result is
     (Plain (F_Grad, (others => <>), [Nose_Radius, P_E, P_Inf, Rho_E]));
   function Newtonian_Velocity_Gradient_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Grad, (others => <>), Values, Std_Devs, Correlation));
   function Newtonian_Velocity_Gradient_U (Nose_Radius, P_E, P_Inf, Rho_E : Measured)
      return Uncertain_Result is
     (Newtonian_Velocity_Gradient_Propagate
        (Values_Of ([Nose_Radius, P_E, P_Inf, Rho_E]), Std_Devs_Of ([Nose_Radius, P_E, P_Inf, Rho_E])));

   --  Fay and Riddell.
   function Fay_Riddell_Heat_Flux_With
     (Set_Key : String;
      Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient : Long_Float)
      return Result is
     (Plain (F_FR, Make_Ctx (F_FR, Set_Key),
             [Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient]));
   function Fay_Riddell_Heat_Flux
     (Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient : Long_Float)
      return Result is
     (Fay_Riddell_Heat_Flux_With
        (Fay_Riddell_1958, Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis,
         Velocity_Gradient));
   function Fay_Riddell_Heat_Flux_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is
     (Propagate (F_FR, Make_Ctx (F_FR, Set_Key), Values, Std_Devs, Correlation));
   function Fay_Riddell_Heat_Flux_U
     (Set_Key : String;
      Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient : Measured)
      return Uncertain_Result
   is
      M : constant Measured_Array :=
        [Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient];
   begin
      return Fay_Riddell_Heat_Flux_Propagate (Set_Key, Values_Of (M), Std_Devs_Of (M));
   end Fay_Riddell_Heat_Flux_U;

   --  Radiative heat flux for Venus.
   function Radiative_Heat_Flux_Venus_With
     (Set_Key : String; Density, Speed, Nose_Radius : Long_Float) return Result is
     (Plain (F_Venus, Make_Ctx (F_Venus, Set_Key), [Density, Speed, Nose_Radius]));
   function Radiative_Heat_Flux_Venus (Density, Speed, Nose_Radius : Long_Float) return Result is
     (Radiative_Heat_Flux_Venus_With (Venus_Radiative, Density, Speed, Nose_Radius));

   function Radiative_Heat_Flux_Venus_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result
   is
      C : constant Ctx := Make_Ctx (F_Venus, Set_Key);
      Plain_R : constant Uncertain_Result := Propagate (F_Venus, C, Values, Std_Devs, Correlation);
   begin
      if Plain_R.Status /= Ok or else Values'Length /= 3 or else Std_Devs'Length /= 3 then
         return Plain_R;
      end if;
      declare
         Sd_V : constant Long_Float := Std_Devs (Std_Devs'First + 1);
         V : constant Real_Array (1 .. 3) := Values;
      begin
         if Is_Finite (Sd_V) and then Sd_V > 0.0 and then abs (V (2) - C.Seam) < 2.0 * Sd_V then
            declare
               CH : Ctx := C;
               CL : Ctx := C;
               At_Seam : constant Real_Array (1 .. 3) := [V (1), C.Seam, V (3)];
            begin
               CH.Branch := High;
               CL.Branch := Low;
               declare
                  Hi : constant Core_Out := Core (F_Venus, CH, At_Seam);
                  Lo : constant Core_Out := Core (F_Venus, CL, At_Seam);
                  Pa : constant Uncertain_Result := Propagate (F_Venus, CH, Values, Std_Devs, Correlation);
                  Pb : constant Uncertain_Result := Propagate (F_Venus, CL, Values, Std_Devs, Correlation);
                  Best : Uncertain_Result := (if Pa.Std_Dev >= Pb.Std_Dev then Pa else Pb);
               begin
                  if Hi.Status /= Ok or else Lo.Status /= Ok or else Pa.Status /= Ok or else Pb.Status /= Ok then
                     return (Status => (if Pa.Status /= Ok then Pa.Status elsif Pb.Status /= Ok then Pb.Status
                                         elsif Hi.Status /= Ok then Hi.Status else Lo.Status),
                             Count => 3, others => <>);
                  end if;
                  if abs (Hi.Value - Lo.Value) > Step_Fraction * Best.Std_Dev then
                     return (Status => Unavailable, Count => 3,
                             Argument => Names.To_Bounded_String ("speed"),
                             Reason => Names.To_Bounded_String
                               ("speed is within 2 standard deviations of the seam"),
                             others => <>);
                  end if;
                  Best.Warning := Near_Limit;
                  Best.Argument := Names.To_Bounded_String ("speed");
                  return Best;
               end;
            end;
         end if;
      end;
      return Plain_R;
   end Radiative_Heat_Flux_Venus_Propagate;

   function Radiative_Heat_Flux_Venus_U
     (Set_Key : String; Density, Speed, Nose_Radius : Measured) return Uncertain_Result is
     (Radiative_Heat_Flux_Venus_Propagate
        (Set_Key, Values_Of ([Density, Speed, Nose_Radius]), Std_Devs_Of ([Density, Speed, Nose_Radius])));

   --  Radiative equilibrium temperature.
   function Radiative_Equilibrium_Temperature_With
     (S : Settings.Settings_Type; Heat_Flux, Emissivity : Long_Float) return Result is
     (Plain (F_Eq, Eq_Ctx (S), [Heat_Flux, Emissivity]));
   function Radiative_Equilibrium_Temperature (Heat_Flux, Emissivity : Long_Float) return Result is
     (Radiative_Equilibrium_Temperature_With (Settings.Default, Heat_Flux, Emissivity));
   function Radiative_Equilibrium_Temperature_Propagate
     (S : Settings.Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result is
     (Propagate (F_Eq, Eq_Ctx (S), Values, Std_Devs, Correlation));
   function Radiative_Equilibrium_Temperature_U
     (S : Settings.Settings_Type; Heat_Flux, Emissivity : Measured) return Uncertain_Result is
     (Radiative_Equilibrium_Temperature_Propagate
        (S, Values_Of ([Heat_Flux, Emissivity]), Std_Devs_Of ([Heat_Flux, Emissivity])));

   --  Ablation.
   function Ablated_Mass_Per_Area (Heat_Load, Effective_Heat_Of_Ablation : Long_Float) return Result is
     (Plain (F_Mass, (others => <>), [Heat_Load, Effective_Heat_Of_Ablation]));
   function Ablated_Mass_Per_Area_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Mass, (others => <>), Values, Std_Devs, Correlation));
   function Ablated_Mass_Per_Area_U (Heat_Load, Effective_Heat_Of_Ablation : Measured)
      return Uncertain_Result is
     (Ablated_Mass_Per_Area_Propagate
        (Values_Of ([Heat_Load, Effective_Heat_Of_Ablation]),
         Std_Devs_Of ([Heat_Load, Effective_Heat_Of_Ablation])));

   function Recession_Depth (Heat_Load, Effective_Heat_Of_Ablation, Density : Long_Float) return Result is
     (Plain (F_Rec, (others => <>), [Heat_Load, Effective_Heat_Of_Ablation, Density]));
   function Recession_Depth_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Rec, (others => <>), Values, Std_Devs, Correlation));
   function Recession_Depth_U (Heat_Load, Effective_Heat_Of_Ablation, Density : Measured)
      return Uncertain_Result is
     (Recession_Depth_Propagate
        (Values_Of ([Heat_Load, Effective_Heat_Of_Ablation, Density]),
         Std_Devs_Of ([Heat_Load, Effective_Heat_Of_Ablation, Density])));

   --  Shock standoff.
   function Shock_Standoff_Ratio (Mach, A, B : Long_Float) return Result is
     (Plain (F_Stand, (others => <>), [Mach, A, B]));
   function Shock_Standoff_Ratio_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Propagate (F_Stand, (others => <>), Values, Std_Devs, Correlation));
   function Shock_Standoff_Ratio_U (Mach, A, B : Measured) return Uncertain_Result is
     (Shock_Standoff_Ratio_Propagate (Values_Of ([Mach, A, B]), Std_Devs_Of ([Mach, A, B])));

   --  Mixture coefficient (NASA TR R-376 Eq. 44).
   function Mixture_Coefficient (Keys : Key_Array; Fractions : Real_Array) return Uncertain_Result is
      Total, S : Long_Float := 0.0;
      Var : Long_Float := 0.0;
      K : Long_Float;
      function Bad (Arg : String; Kind : Status_Kind := Out_Of_Range) return Uncertain_Result is
        ((Status => Kind, Argument => Names.To_Bounded_String (Arg), others => <>));
      function Coef_Of (I : Positive) return Coef is
        (Find (Names.To_String (Keys (Keys'First + I - 1)), "coefficient"));
   begin
      if Keys'Length = 0 or else Keys'Length /= Fractions'Length then
         return Bad ("parts");
      end if;
      for I in 1 .. Keys'Length loop
         declare
            Key : constant String := Names.To_String (Keys (Keys'First + I - 1));
            Ci : constant Long_Float := Fractions (Fractions'First + I - 1);
         begin
            if Key = Sutton_Graves_Mars then
               return Bad ("parts");
            elsif not Starts (Key, "tr_r376_") or else not Inside (Coef_Of (I).V, Pos) then
               return Bad ("set_key", Bad_Setting);
            end if;
            if not (Is_Finite (Ci) and then Ci > 0.0 and then Ci <= 1.0) then
               return Bad ("parts");
            end if;
            Total := Total + Ci;
            S := S + Ci / Sq (Coef_Of (I).V);
         end;
      end loop;
      if abs (Total - 1.0) > Sum_Tolerance then
         return Bad ("parts");
      end if;
      K := 1.0 / Sqrt (S);
      for I in 1 .. Keys'Length loop
         declare
            Ki : constant Long_Float := Coef_Of (I).V;
            D : constant Long_Float := K * K * K * Fractions (Fractions'First + I - 1) / (Ki * Ki * Ki);
         begin
            Var := Var + Sq (D * Coef_Of (I).Sd);
         end;
      end loop;
      return (Status => Ok, Value => K, Std_Dev => Sqrt (Var), others => <>);
   end Mixture_Coefficient;

end Ricemath_Edl.Heating;
