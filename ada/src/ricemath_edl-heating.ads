--  Heating module: stagnation-point heating, wall temperature and first heat shield estimates.
--  Units are SI (m, kg, s, Pa, W/m^2, J/kg, K). A function gives a Result; a bad input gives a
--  status and the name of the argument, never an exception. A set is chosen by its key; the
--  coefficients come from spec/calibrations/shipped.tsv through Heating_Data.
--  The relations are for one point (the stagnation point), a cold wall and gas in equilibrium.
with Ricemath_Edl.Settings;
with Ricemath_Edl.Uncertainty; use Ricemath_Edl.Uncertainty;

package Ricemath_Edl.Heating is

   --  Keys of the shipped sets.
   Sutton_Graves_Mars : constant String := "sutton_graves_mars";
   Tr_R376_Air : constant String := "tr_r376_air";
   Fay_Riddell_1958 : constant String := "fay_riddell_1958";
   Venus_Radiative : constant String := "venus_radiative";

   No_Correlation : constant Matrix (1 .. 1, 1 .. 1) := (others => (others => 1.0));

   type Key_Array is array (Positive range <>) of Names.Bounded_String;

   function Mixture_Coefficient (Keys : Key_Array; Fractions : Real_Array) return Uncertain_Result;
   --  K of a gas mixture, 1/K^2 = sum c_i / K_i^2 (NASA TR R-376 Eq. 44). Value and Std_Dev; the sets
   --  are of the form "enthalpy" (the keys tr_r376_*); the fractions are above 0 and add to 1.

   --  Convective heat flux q = k sqrt (rho / Rn) V^3 in W/m^2; Density kg/m^3, Speed m/s, Nose_Radius m.
   function Convective_Heat_Flux
     (Density, Speed, Nose_Radius : Long_Float; Set_Key : String) return Result;
   function Convective_Heat_Flux_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Convective_Heat_Flux_U
     (Set_Key : String; Density, Speed, Nose_Radius : Measured) return Uncertain_Result;

   --  q = K sqrt (ps / Rn) (hs - hw) with ps in atm; Pa, m, J/kg, J/kg; the set has the form "enthalpy".
   function Convective_Heat_Flux_Enthalpy
     (Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy : Long_Float;
      Set_Key : String) return Result;
   function Convective_Heat_Flux_Enthalpy_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Convective_Heat_Flux_Enthalpy_U
     (Set_Key : String; Stagnation_Pressure, Nose_Radius, Stagnation_Enthalpy, Wall_Enthalpy : Measured)
      return Uncertain_Result;

   --  (1 / Rn) sqrt (2 (pe - p_inf) / rho_e) in 1/s; pe > p_inf >= 0.
   function Newtonian_Velocity_Gradient (Nose_Radius, P_E, P_Inf, Rho_E : Long_Float) return Result;
   function Newtonian_Velocity_Gradient_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;
   function Newtonian_Velocity_Gradient_U (Nose_Radius, P_E, P_Inf, Rho_E : Measured)
      return Uncertain_Result;

   --  Fay and Riddell 1958 in W/m^2: rho kg/m^3, mu Pa s, h J/kg (0 <= h_w < h_e), 1/s for the gradient.
   function Fay_Riddell_Heat_Flux
     (Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient : Long_Float)
      return Result;
   function Fay_Riddell_Heat_Flux_With
     (Set_Key : String;
      Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient : Long_Float)
      return Result;
   function Fay_Riddell_Heat_Flux_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Fay_Riddell_Heat_Flux_U
     (Set_Key : String;
      Rho_E, Mu_E, Rho_W, Mu_W, H_E, H_W, H_Dissociation, Prandtl, Lewis, Velocity_Gradient : Measured)
      return Uncertain_Result;

   --  Radiative heat flux for Venus in W/m^2: q = a V^b rho^1.2 Rn^0.49; speed up to 12000 m/s,
   --  nose radius 0.20 to 0.75 m.
   function Radiative_Heat_Flux_Venus (Density, Speed, Nose_Radius : Long_Float) return Result;
   function Radiative_Heat_Flux_Venus_With
     (Set_Key : String; Density, Speed, Nose_Radius : Long_Float) return Result;
   function Radiative_Heat_Flux_Venus_Propagate
     (Set_Key : String; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   --  Near the seam speed the result has Near_Limit, or Unavailable when the step is too large.
   function Radiative_Heat_Flux_Venus_U
     (Set_Key : String; Density, Speed, Nose_Radius : Measured) return Uncertain_Result;

   --  T = (q / (eps sigma))^(1/4) in K; sigma is the setting constants.stefan_boltzmann_constant.
   function Radiative_Equilibrium_Temperature (Heat_Flux, Emissivity : Long_Float) return Result;
   function Radiative_Equilibrium_Temperature_With
     (S : Settings.Settings_Type; Heat_Flux, Emissivity : Long_Float) return Result;
   function Radiative_Equilibrium_Temperature_Propagate
     (S : Settings.Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Radiative_Equilibrium_Temperature_U
     (S : Settings.Settings_Type; Heat_Flux, Emissivity : Measured) return Uncertain_Result;

   --  m = Q / Q* in kg/m^2 (heat load J/m^2, effective heat of ablation J/kg).
   function Ablated_Mass_Per_Area (Heat_Load, Effective_Heat_Of_Ablation : Long_Float) return Result;
   function Ablated_Mass_Per_Area_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;
   function Ablated_Mass_Per_Area_U (Heat_Load, Effective_Heat_Of_Ablation : Measured)
      return Uncertain_Result;

   --  s = Q / (Q* rho) in m.
   function Recession_Depth (Heat_Load, Effective_Heat_Of_Ablation, Density : Long_Float) return Result;
   function Recession_Depth_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;
   function Recession_Depth_U (Heat_Load, Effective_Heat_Of_Ablation, Density : Measured)
      return Uncertain_Result;

   --  Shock standoff ratio a exp (b / M^2); M > 1.
   function Shock_Standoff_Ratio (Mach, A, B : Long_Float) return Result;
   function Shock_Standoff_Ratio_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;
   function Shock_Standoff_Ratio_U (Mach, A, B : Measured) return Uncertain_Result;

end Ricemath_Edl.Heating;
