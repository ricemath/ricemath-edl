with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Edl.Plasma is

   use Ada.Numerics.Long_Elementary_Functions;

   type Func is (Ion, Dens, PF, Crit, Debye, Idx_Re, Idx_Im, Att, Layer);
   N_In : constant array (Func) of Positive := (4, 4, 1, 1, 2, 3, 3, 3, 4);
   subtype Input_Index is Positive range 1 .. 4;
   type Kind is (Pos, Non_Neg);
   type Kinds is array (Input_Index) of Kind;
   Kind_Of : constant array (Func) of Kinds :=
     (Ion | Dens => (others => Pos), PF => (others => Non_Neg), Crit => (others => Pos),
      Debye => (Pos, Pos, Pos, Pos),
      Idx_Re | Idx_Im | Att => (Non_Neg, Pos, Non_Neg, Pos),
      Layer => (Non_Neg, Pos, Non_Neg, Non_Neg));

   function NB (S : String) return Names.Bounded_String is (Names.To_Bounded_String (S));
   Ion_Names : constant Name_Array := (NB ("temperature"), NB ("pressure"), NB ("ionization_energy_ev"), NB ("partition_ratio"));
   Density : constant Names.Bounded_String := NB ("electron_density");
   Idx_Names : constant Name_Array := (Density, NB ("frequency"), NB ("collision_frequency"));
   function Names_Of (F : Func) return Name_Array is
     (case F is
         when Ion | Dens => Ion_Names,
         when PF => (1 => Density),
         when Crit => (1 => NB ("frequency")),
         when Debye => (NB ("temperature"), Density),
         when Idx_Re | Idx_Im | Att => Idx_Names,
         when Layer => Idx_Names & NB ("thickness"));
   --  The input whose name a not-finite result reports.
   function Finite_Name (F : Func) return Names.Bounded_String is
     (case F is
         when Ion => NB ("temperature"), when Dens => NB ("pressure"), when Crit => NB ("frequency"),
         when Layer => NB ("thickness"), when others => Density);

   Setting_Keys : constant array (1 .. 6) of access constant String :=
     (new String'("vacuum_permittivity"), new String'("constants.electron_mass"),
      new String'("constants.elementary_charge"), new String'("constants.boltzmann_constant"),
      new String'("constants.planck_constant"), new String'("constants.speed_of_light"));
   EPS0 : constant := 1;
   ME : constant := 2;
   QE : constant := 3;
   KB : constant := 4;
   PLANCK : constant := 5;
   C0 : constant := 6;

   type Consts is record
      V, Sd : Real_Array (1 .. 6) := (others => 0.0);
   end record;

   Two_Pi : constant Long_Float := 2.0 * Ada.Numerics.Pi;
   Db_Per_Neper : constant Long_Float := 20.0 / Log (10.0);

   function Sq (X : Long_Float) return Long_Float is (X * X);

   function Hypot (A, B : Long_Float) return Long_Float is
      X : constant Long_Float := abs A;
      Y : constant Long_Float := abs B;
   begin
      if X = 0.0 and then Y = 0.0 then
         return 0.0;
      elsif X >= Y then
         return X * Sqrt (1.0 + Sq (Y / X));
      else
         return Y * Sqrt (1.0 + Sq (X / Y));
      end if;
   end Hypot;

   procedure Load (S : Settings_Type; C : out Consts; Bad : out Boolean; Key : out Names.Bounded_String) is
      Found : Boolean;
   begin
      Bad := False;
      Key := Names.Null_Bounded_String;
      for I in 1 .. 6 loop
         declare
            E : constant Settings.Entry_Value := Settings.Get (S, Setting_Keys (I).all, Found);
         begin
            if not Found or else not Is_Finite (E.Value) or else E.Value <= 0.0
              or else not Is_Finite (E.Std_Dev) or else E.Std_Dev < 0.0
            then
               Bad := True;
               Key := NB (Setting_Keys (I).all);
               return;
            end if;
            C.V (I) := E.Value;
            C.Sd (I) := E.Std_Dev;
         end;
      end loop;
   end Load;

   subtype Grad4 is Real_Array (1 .. 4);
   subtype Set6 is Real_Array (1 .. 6);

   --  Cold plasma index: values, partials in the 3 inputs and in the 6 settings.
   procedure Index_Core
     (C : Consts; X : Real_Array; Re, Im : out Long_Float; D_Re, D_Im : out Real_Array;
      S_Re, S_Im : out Set6; Err : out Status_Kind)
   is
      Nn : constant Long_Float := X (1);
      F : constant Long_Float := X (2);
      Nu : constant Long_Float := X (3);
      E_0 : constant Long_Float := C.V (EPS0);
      Me_V : constant Long_Float := C.V (ME);
      Qe_V : constant Long_Float := C.V (QE);
      Q : constant Long_Float := Qe_V * Qe_V / (E_0 * Me_V);
      W : constant Long_Float := Two_Pi * F;
      D : constant Long_Float := W * W + Nu * Nu;
      Qn : constant Long_Float := Q * Nn / D;
      A : constant Long_Float := 1.0 - Qn;
      B : constant Long_Float := -(Nu / W) * Qn;
      M : constant Long_Float := Hypot (A, B);
      R, I : Long_Float;
      D2 : constant Long_Float := D * D;
      Dd_F : constant Long_Float := 2.0 * W * Two_Pi;

      procedure Ds (Da, Db : Long_Float; Dr, Di : out Long_Float) is
      begin
         Dr := (Da * Re + Db * Im) / (2.0 * M);
         Di := (Db * Re - Da * Im) / (2.0 * M);
      end Ds;
      Rn, Inn, Rf, Iff, Rnu, Inu, Rq, Iq : Long_Float;
   begin
      Err := Ok;
      Re := 0.0; Im := 0.0; D_Re := (others => 0.0); D_Im := (others => 0.0);
      S_Re := (others => 0.0); S_Im := (others => 0.0);
      if not Is_Finite (A) or else not Is_Finite (B) then
         Err := Not_Finite;
         return;
      end if;
      if M = 0.0 then
         Re := 0.0; Im := 0.0;
      elsif A >= 0.0 then
         R := Sqrt (0.5 * (M + A));
         Re := R;
         Im := B / (2.0 * R);
      else
         I := Sqrt (0.5 * (M - A));
         Re := abs B / (2.0 * I);
         Im := Long_Float'Copy_Sign (I, B);
      end if;
      Im := Im + 0.0;
      Ds (-Q / D, -(Nu / W) * Q / D, Rn, Inn);
      Ds (Q * Nn / D2 * Dd_F,
          Two_Pi * Nu * Q * Nn * (D + 2.0 * W * W) / Sq (W * D), Rf, Iff);
      Ds (Q * Nn * 2.0 * Nu / D2, -Q * Nn * (W * W - Nu * Nu) / (W * D2), Rnu, Inu);
      Ds ((A - 1.0) / Q, B / Q, Rq, Iq);
      D_Re (1 .. 3) := (Rn, Rf, Rnu);
      D_Im (1 .. 3) := (Inn, Iff, Inu);
      S_Re (EPS0) := -Rq * Q / E_0;  S_Im (EPS0) := -Iq * Q / E_0;
      S_Re (ME) := -Rq * Q / Me_V;    S_Im (ME) := -Iq * Q / Me_V;
      S_Re (QE) := 2.0 * Rq * Q / Qe_V; S_Im (QE) := 2.0 * Iq * Q / Qe_V;
   end Index_Core;

   --  Value, partials in the inputs (G) and the settings (GS) of one function.
   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "The branch count follows the formula table of one function; a split would hide the formula.");
   procedure Core
     (F : Func; C : Consts; X : Real_Array; Val : out Long_Float; G : out Grad4; GS : out Set6;
      Err : out Status_Kind; Arg : out Names.Bounded_String)
   is
      Nm : constant Name_Array := Names_Of (F);
   begin
      Val := 0.0; G := (others => 0.0); GS := (others => 0.0); Err := Ok; Arg := Names.Null_Bounded_String;
      if X'Length /= N_In (F) then
         Err := Out_Of_Range;
         return;
      end if;
      for I in 1 .. N_In (F) loop
         declare
            V : constant Long_Float := X (X'First + I - 1);
         begin
            if not Is_Finite (V) or else V < 0.0 or else (Kind_Of (F) (I) = Pos and then V = 0.0) then
               Err := Out_Of_Range;
               Arg := Nm (I);
               return;
            end if;
         end;
      end loop;
      declare
         V : constant Real_Array (1 .. N_In (F)) := X;
         E_0 : constant Long_Float := C.V (EPS0);
         Me_V : constant Long_Float := C.V (ME);
         Qe_V : constant Long_Float := C.V (QE);
         K : constant Long_Float := C.V (KB);
         H : constant Long_Float := C.V (PLANCK);
         C_0 : constant Long_Float := C.V (C0);
      begin
         case F is
            when Ion | Dens =>
               declare
                  T : constant Long_Float := V (1);
                  P : constant Long_Float := V (2);
                  Chi_Ev : constant Long_Float := V (3);
                  Gp : constant Long_Float := V (4);
                  Kt : constant Long_Float := K * T;
                  Chi : constant Long_Float := Chi_Ev * Qe_V;
                  Tt : constant Long_Float :=
                    Log (2.0 * Gp) + 1.5 * Log (Two_Pi * Me_V * Kt / (H * H)) - Chi / Kt + Log (Kt / P);
                  Xs, Omx2, E : Long_Float;
                  Dxdt : Long_Float;
                  Dt_In : Grad4;
                  Dt_Set : Set6 := (others => 0.0);
               begin
                  if not Is_Finite (Tt) then
                     Err := Not_Finite;
                     Arg := NB ("temperature");
                     return;
                  end if;
                  if Tt < 0.0 then
                     E := Exp (Tt);
                     Xs := Exp (0.5 * Tt) / Sqrt (1.0 + E);
                     Omx2 := 1.0 / (1.0 + E);
                  else
                     E := Exp (-Tt);
                     Xs := 1.0 / Sqrt (1.0 + E);
                     Omx2 := E / (1.0 + E);
                  end if;
                  Dxdt := 0.5 * Xs * Omx2;
                  Dt_Set (ME) := 1.5 / Me_V;
                  Dt_Set (QE) := -Chi_Ev / Kt;
                  Dt_Set (KB) := 2.5 / K + Chi / (K * Kt);
                  Dt_Set (PLANCK) := -3.0 / H;
                  Dt_In := (2.5 / T + Chi / (Kt * T), -1.0 / P, -Qe_V / Kt, 1.0 / Gp);
                  if F = Ion then
                     Val := Xs;
                     G := [for I in 1 .. 4 => Dxdt * Dt_In (I)];
                     GS := [for I in 1 .. 6 => Dxdt * Dt_Set (I)];
                  else
                     declare
                        U : constant Long_Float := Xs / (1.0 + Xs);
                        Du : constant Long_Float := 1.0 / Sq (1.0 + Xs) * Dxdt;
                        Total : constant Long_Float := P / (K * T);
                        Nn : constant Long_Float := U * Total;
                     begin
                        if not Is_Finite (Nn) then
                           Err := Not_Finite;
                           Arg := NB ("pressure");
                           return;
                        end if;
                        Val := Nn;
                        G := [for I in 1 .. 4 => Total * Du * Dt_In (I)];
                        G (1) := G (1) - Nn / T;
                        G (2) := G (2) + U / (K * T);
                        GS := [for I in 1 .. 6 => Total * Du * Dt_Set (I)];
                        GS (KB) := GS (KB) - Nn / K;
                     end;
                  end if;
               end;
            when PF =>
               Val := Sqrt (V (1) * Qe_V * Qe_V / (E_0 * Me_V)) / Two_Pi;
               G (1) := (if V (1) = 0.0 then Long_Float'Last * 2.0 else Val / (2.0 * V (1)));
               GS (EPS0) := -Val / (2.0 * E_0);
               GS (ME) := -Val / (2.0 * Me_V);
               GS (QE) := Val / Qe_V;
            when Crit =>
               declare
                  W : constant Long_Float := Two_Pi * V (1);
               begin
                  Val := E_0 * Me_V * W * W / (Qe_V * Qe_V);
                  G (1) := 2.0 * Val / V (1);
                  GS (EPS0) := Val / E_0;
                  GS (ME) := Val / Me_V;
                  GS (QE) := -2.0 * Val / Qe_V;
               end;
            when Debye =>
               Val := Sqrt (E_0 * K * V (1) / (V (2) * Qe_V * Qe_V));
               G (1 .. 2) := (Val / (2.0 * V (1)), -Val / (2.0 * V (2)));
               GS (EPS0) := Val / (2.0 * E_0);
               GS (KB) := Val / (2.0 * K);
               GS (QE) := -Val / Qe_V;
            when Idx_Re | Idx_Im | Att | Layer =>
               declare
                  Re, Im : Long_Float;
                  Dre, Dim : Real_Array (1 .. 3);
                  Sre, Sim : Set6;
                  Err2 : Status_Kind;
                  W : constant Long_Float := Two_Pi * V (2);
                  Kk : constant Long_Float := Db_Per_Neper * W / C_0;
                  At_V : Long_Float;
                  Ag : Real_Array (1 .. 3);
                  Ags : Set6;
               begin
                  Index_Core (C, V (1 .. 3), Re, Im, Dre, Dim, Sre, Sim, Err2);
                  if Err2 /= Ok then
                     Err := Err2;
                     Arg := Density;
                     return;
                  end if;
                  case F is
                     when Idx_Re =>
                        Val := Re; G (1 .. 3) := Dre; GS := Sre;
                     when Idx_Im =>
                        Val := Im; G (1 .. 3) := Dim; GS := Sim;
                     when others =>
                        At_V := -Kk * Im;
                        if not Is_Finite (At_V) then
                           Err := Not_Finite;
                           Arg := Density;
                           return;
                        end if;
                        Ag := [for J in 1 .. 3 => -Kk * Dim (J)];
                        Ag (2) := Ag (2) + At_V / V (2);
                        Ags := [for J in 1 .. 6 => -Kk * Sim (J)];
                        Ags (C0) := -At_V / C_0;
                        if F = Att then
                           Val := At_V; G (1 .. 3) := Ag; GS := Ags;
                        else
                           Val := At_V * V (4);
                           if not Is_Finite (Val) then
                              Err := Not_Finite;
                              Arg := NB ("thickness");
                              return;
                           end if;
                           G := (Ag (1) * V (4), Ag (2) * V (4), Ag (3) * V (4), At_V);
                           GS := [for J in 1 .. 6 => Ags (J) * V (4)];
                        end if;
                  end case;
               end;
         end case;
      end;
      if not Is_Finite (Val) then
         Err := Not_Finite;
         Arg := Finite_Name (F);
      end if;
   end Core;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Fail (Kind : Status_Kind; Arg, Reason : Names.Bounded_String) return Result is
     (Status => Kind, Value => 0.0, Argument => Arg, Reason => Reason);

   function Plain (F : Func; S : Settings_Type; X : Real_Array) return Result is
      C : Consts;
      Bad : Boolean;
      Key : Names.Bounded_String;
      V : Long_Float;
      G : Grad4;
      GS : Set6;
      Err : Status_Kind;
      Arg : Names.Bounded_String;
   begin
      Load (S, C, Bad, Key);
      if Bad then
         return Fail (Bad_Setting, Key, Names.Null_Bounded_String);
      end if;
      Core (F, C, X, V, G, GS, Err, Arg);
      if Err /= Ok then
         return Fail (Err, Arg, Names.Null_Bounded_String);
      end if;
      return (Status => Ok, Value => V, others => <>);
   end Plain;

   function Prop
     (F : Func; S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix)
      return Uncertain_Result
   is
      C : Consts;
      Bad : Boolean;
      Key : Names.Bounded_String;
      V : Long_Float;
      G : Grad4;
      GS : Set6;
      Err : Status_Kind;
      Arg : Names.Bounded_String;
      Nn : constant Positive := N_In (F);
      Set_Var : Long_Float := 0.0;
      Closed : Flag_Array (1 .. Nn);
   begin
      Load (S, C, Bad, Key);
      if Bad then
         return (Status => Bad_Setting, Argument => Key, others => <>);
      end if;
      Core (F, C, Values, V, G, GS, Err, Arg);
      if Err /= Ok then
         return (Status => Err, Argument => Arg, Count => Nn, others => <>);
      end if;
      for I in 1 .. Nn loop
         if not Is_Finite (G (I)) then
            return (Status => Unavailable, Argument => Names_Of (F) (I), Count => Nn, others => <>);
         end if;
         Closed (I) := Kind_Of (F) (I) = Non_Neg;
      end loop;
      for I in 1 .. 6 loop
         Set_Var := Set_Var + Sq (GS (I) * C.Sd (I));
      end loop;
      return Finish (V, G (1 .. Nn), Values, Std_Devs, Correlation, Set_Var, Names_Of (F), Closed);
   end Prop;

   function Idx (S : Settings_Type; X : Real_Array) return Index_Result is
      Re : constant Result := Plain (Idx_Re, S, X);
      Im : constant Result := Plain (Idx_Im, S, X);
   begin
      if Re.Status /= Ok then
         return (Status => Re.Status, Argument => Re.Argument, others => <>);
      elsif Im.Status /= Ok then
         return (Status => Im.Status, Argument => Im.Argument, others => <>);
      end if;
      return (Status => Ok, Re => Re.Value, Im => Im.Value, others => <>);
   end Idx;


   function Ionization_Fraction (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result is
     (Plain (Ion, Settings.Default, (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio)));
   function Ionization_Fraction_With (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result is
     (Plain (Ion, S, (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio)));
   function Ionization_Fraction_U (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Measured) return Uncertain_Result is
     (Ionization_Fraction_Propagate (S, Values_Of ((Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio)), Std_Devs_Of ((Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio))));
   function Ionization_Fraction_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (Ion, S, Values, Std_Devs, Correlation));

   function Electron_Density (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result is
     (Plain (Dens, Settings.Default, (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio)));
   function Electron_Density_With (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result is
     (Plain (Dens, S, (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio)));
   function Electron_Density_U (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Measured) return Uncertain_Result is
     (Electron_Density_Propagate (S, Values_Of ((Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio)), Std_Devs_Of ((Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio))));
   function Electron_Density_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (Dens, S, Values, Std_Devs, Correlation));

   function Plasma_Frequency (Electron_Density : Long_Float) return Result is
     (Plain (PF, Settings.Default, (1 => Electron_Density)));
   function Plasma_Frequency_With (S : Settings_Type; Electron_Density : Long_Float) return Result is
     (Plain (PF, S, (1 => Electron_Density)));
   function Plasma_Frequency_U (S : Settings_Type; Electron_Density : Measured) return Uncertain_Result is
     (Plasma_Frequency_Propagate (S, (1 => Electron_Density.Value), (1 => Electron_Density.Std_Dev)));
   function Plasma_Frequency_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (PF, S, Values, Std_Devs, Correlation));

   function Critical_Electron_Density (Frequency : Long_Float) return Result is
     (Plain (Crit, Settings.Default, (1 => Frequency)));
   function Critical_Electron_Density_With (S : Settings_Type; Frequency : Long_Float) return Result is
     (Plain (Crit, S, (1 => Frequency)));
   function Critical_Electron_Density_U (S : Settings_Type; Frequency : Measured) return Uncertain_Result is
     (Critical_Electron_Density_Propagate (S, (1 => Frequency.Value), (1 => Frequency.Std_Dev)));
   function Critical_Electron_Density_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (Crit, S, Values, Std_Devs, Correlation));

   function Debye_Length (Temperature, Electron_Density : Long_Float) return Result is
     (Plain (Debye, Settings.Default, (Temperature, Electron_Density)));
   function Debye_Length_With (S : Settings_Type; Temperature, Electron_Density : Long_Float) return Result is
     (Plain (Debye, S, (Temperature, Electron_Density)));
   function Debye_Length_U (S : Settings_Type; Temperature, Electron_Density : Measured) return Uncertain_Result is
     (Debye_Length_Propagate (S, (Temperature.Value, Electron_Density.Value), (Temperature.Std_Dev, Electron_Density.Std_Dev)));
   function Debye_Length_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (Debye, S, Values, Std_Devs, Correlation));

   function Plasma_Refractive_Index (Electron_Density, Frequency, Collision_Frequency : Long_Float) return Index_Result is
     (Idx (Settings.Default, (Electron_Density, Frequency, Collision_Frequency)));
   function Plasma_Refractive_Index_With (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Long_Float) return Index_Result is
     (Idx (S, (Electron_Density, Frequency, Collision_Frequency)));
   function Plasma_Refractive_Index_U (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Measured) return Index_Uncertain is
     (Plasma_Refractive_Index_Propagate
        (S, Values_Of ((Electron_Density, Frequency, Collision_Frequency)),
         Std_Devs_Of ((Electron_Density, Frequency, Collision_Frequency))));
   function Plasma_Refractive_Index_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Index_Uncertain is
     (Re => Prop (Idx_Re, S, Values, Std_Devs, Correlation), Im => Prop (Idx_Im, S, Values, Std_Devs, Correlation));

   function Plasma_Attenuation_Db_Per_M (Electron_Density, Frequency, Collision_Frequency : Long_Float) return Result is
     (Plain (Att, Settings.Default, (Electron_Density, Frequency, Collision_Frequency)));
   function Plasma_Attenuation_Db_Per_M_With (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Long_Float) return Result is
     (Plain (Att, S, (Electron_Density, Frequency, Collision_Frequency)));
   function Plasma_Attenuation_Db_Per_M_U (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Measured) return Uncertain_Result is
     (Plasma_Attenuation_Db_Per_M_Propagate
        (S, Values_Of ((Electron_Density, Frequency, Collision_Frequency)),
         Std_Devs_Of ((Electron_Density, Frequency, Collision_Frequency))));
   function Plasma_Attenuation_Db_Per_M_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (Att, S, Values, Std_Devs, Correlation));

   function Layer_Attenuation_Db (Electron_Density, Frequency, Collision_Frequency, Thickness : Long_Float) return Result is
     (Plain (Layer, Settings.Default, (Electron_Density, Frequency, Collision_Frequency, Thickness)));
   function Layer_Attenuation_Db_With (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency, Thickness : Long_Float) return Result is
     (Plain (Layer, S, (Electron_Density, Frequency, Collision_Frequency, Thickness)));
   function Layer_Attenuation_Db_U (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency, Thickness : Measured) return Uncertain_Result is
     (Layer_Attenuation_Db_Propagate
        (S, Values_Of ((Electron_Density, Frequency, Collision_Frequency, Thickness)),
         Std_Devs_Of ((Electron_Density, Frequency, Collision_Frequency, Thickness))));
   function Layer_Attenuation_Db_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result is
     (Prop (Layer, S, Values, Std_Devs, Correlation));

   function Is_Blacked_Out_With (S : Settings_Type; Electron_Density, Frequency : Long_Float) return Result is
   begin
      if not Is_Finite (Frequency) or else Frequency <= 0.0 then
         return Fail (Out_Of_Range, NB ("frequency"), Names.Null_Bounded_String);
      end if;
      declare
         Fp : constant Result := Plasma_Frequency_With (S, Electron_Density);
      begin
         if Fp.Status /= Ok then
            return Fp;
         end if;
         return (Status => Ok, Value => (if Frequency < Fp.Value then 1.0 else 0.0), others => <>);
      end;
   end Is_Blacked_Out_With;

   function Is_Blacked_Out (Electron_Density, Frequency : Long_Float) return Result is
     (Is_Blacked_Out_With (Settings.Default, Electron_Density, Frequency));

end Ricemath_Edl.Plasma;
