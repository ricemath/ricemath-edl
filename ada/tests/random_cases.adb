--  Written by tools/gen_ada_random.py. Do not edit.
with Ricemath_Edl;          use Ricemath_Edl;
with Ricemath_Edl.Heating;
with Ricemath_Edl.Parachute;
with Ricemath_Edl.Plasma;
with Random_Support;        use Random_Support;

package body Random_Cases is

   procedure Dispatch (Name : String; Found : out Boolean) is
   begin
      Found := True;
      if False then
         null;
      elsif Name = "heating_ablated_mass_per_area" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Ablated_Mass_Per_Area (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_ablated_mass_per_area_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Ablated_Mass_Per_Area_U (M (1), M (2));
               P : constant Result := Ricemath_Edl.Heating.Ablated_Mass_Per_Area (M (1).Value, M (2).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "heating_fay_riddell_heat_flux" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Fay_Riddell_Heat_Flux (D (1), D (2), D (3), D (4), D (5), D (6), D (7), D (8), D (9), D (10));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_newtonian_velocity_gradient" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Newtonian_Velocity_Gradient (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_newtonian_velocity_gradient_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Newtonian_Velocity_Gradient_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Heating.Newtonian_Velocity_Gradient (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "heating_radiative_equilibrium_temperature" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Radiative_Equilibrium_Temperature (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_radiative_heat_flux_venus" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Radiative_Heat_Flux_Venus (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_recession_depth" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Recession_Depth (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_recession_depth_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Recession_Depth_U (M (1), M (2), M (3));
               P : constant Result := Ricemath_Edl.Heating.Recession_Depth (M (1).Value, M (2).Value, M (3).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "heating_shock_standoff_ratio" then
            declare
               R : constant Result := Ricemath_Edl.Heating.Shock_Standoff_Ratio (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "heating_shock_standoff_ratio_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Shock_Standoff_Ratio_U (M (1), M (2), M (3));
               P : constant Result := Ricemath_Edl.Heating.Shock_Standoff_Ratio (M (1).Value, M (2).Value, M (3).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "parachute_canopy_diameter" then
            declare
               R : constant Result := Ricemath_Edl.Parachute.Canopy_Diameter (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "parachute_canopy_diameter_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Canopy_Diameter_U (M (1), M (2));
               P : constant Result := Ricemath_Edl.Parachute.Canopy_Diameter (M (1).Value, M (2).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "parachute_descent_rate" then
            declare
               R : constant Result := Ricemath_Edl.Parachute.Descent_Rate (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "parachute_descent_rate_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Descent_Rate_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Parachute.Descent_Rate (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "parachute_drag_area_for_rate" then
            declare
               R : constant Result := Ricemath_Edl.Parachute.Drag_Area_For_Rate (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "parachute_drag_area_for_rate_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Drag_Area_For_Rate_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Parachute.Drag_Area_For_Rate (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "parachute_filling_time" then
            declare
               R : constant Result := Ricemath_Edl.Parachute.Filling_Time (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "parachute_filling_time_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Filling_Time_U (M (1), M (2), M (3));
               P : constant Result := Ricemath_Edl.Parachute.Filling_Time (M (1).Value, M (2).Value, M (3).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "parachute_opening_load" then
            declare
               R : constant Result := Ricemath_Edl.Parachute.Opening_Load (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "parachute_opening_load_u" then
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Opening_Load_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Parachute.Opening_Load (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
      elsif Name = "parachute_opening_load_g" then
            declare
               R : constant Result := Ricemath_Edl.Parachute.Opening_Load_G (D (1), D (2), D (3), D (4), D (5));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_critical_electron_density" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Critical_Electron_Density (D (1));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_debye_length" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Debye_Length (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_electron_density" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Electron_Density (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_ionization_fraction" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Ionization_Fraction (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_is_blacked_out" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Is_Blacked_Out (D (1), D (2));
            begin
               Check_Plain (R, Flag);
            end;
      elsif Name = "plasma_layer_attenuation_db" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Layer_Attenuation_Db (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_plasma_attenuation_db_per_m" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Plasma_Attenuation_Db_Per_M (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
      elsif Name = "plasma_plasma_frequency" then
            declare
               R : constant Result := Ricemath_Edl.Plasma.Plasma_Frequency (D (1));
            begin
               Check_Plain (R, Real);
            end;
      else
         Found := False;
      end if;
   end Dispatch;

end Random_Cases;
