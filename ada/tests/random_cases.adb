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
      case Name is
         when "heating_ablated_mass_per_area" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Ablated_Mass_Per_Area (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_ablated_mass_per_area_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Ablated_Mass_Per_Area_U (M (1), M (2));
               P : constant Result := Ricemath_Edl.Heating.Ablated_Mass_Per_Area (M (1).Value, M (2).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "heating_fay_riddell_heat_flux" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Fay_Riddell_Heat_Flux (D (1), D (2), D (3), D (4), D (5), D (6), D (7), D (8), D (9), D (10));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_newtonian_velocity_gradient" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Newtonian_Velocity_Gradient (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_newtonian_velocity_gradient_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Newtonian_Velocity_Gradient_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Heating.Newtonian_Velocity_Gradient (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "heating_radiative_equilibrium_temperature" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Radiative_Equilibrium_Temperature (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_radiative_heat_flux_venus" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Radiative_Heat_Flux_Venus (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_recession_depth" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Recession_Depth (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_recession_depth_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Recession_Depth_U (M (1), M (2), M (3));
               P : constant Result := Ricemath_Edl.Heating.Recession_Depth (M (1).Value, M (2).Value, M (3).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "heating_shock_standoff_ratio" =>
            declare
               R : constant Result := Ricemath_Edl.Heating.Shock_Standoff_Ratio (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
         when "heating_shock_standoff_ratio_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Heating.Shock_Standoff_Ratio_U (M (1), M (2), M (3));
               P : constant Result := Ricemath_Edl.Heating.Shock_Standoff_Ratio (M (1).Value, M (2).Value, M (3).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "parachute_canopy_diameter" =>
            declare
               R : constant Result := Ricemath_Edl.Parachute.Canopy_Diameter (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
         when "parachute_canopy_diameter_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Canopy_Diameter_U (M (1), M (2));
               P : constant Result := Ricemath_Edl.Parachute.Canopy_Diameter (M (1).Value, M (2).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "parachute_descent_rate" =>
            declare
               R : constant Result := Ricemath_Edl.Parachute.Descent_Rate (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "parachute_descent_rate_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Descent_Rate_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Parachute.Descent_Rate (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "parachute_drag_area_for_rate" =>
            declare
               R : constant Result := Ricemath_Edl.Parachute.Drag_Area_For_Rate (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "parachute_drag_area_for_rate_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Drag_Area_For_Rate_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Parachute.Drag_Area_For_Rate (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "parachute_filling_time" =>
            declare
               R : constant Result := Ricemath_Edl.Parachute.Filling_Time (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
         when "parachute_filling_time_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Filling_Time_U (M (1), M (2), M (3));
               P : constant Result := Ricemath_Edl.Parachute.Filling_Time (M (1).Value, M (2).Value, M (3).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "parachute_opening_load" =>
            declare
               R : constant Result := Ricemath_Edl.Parachute.Opening_Load (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "parachute_opening_load_u" =>
            declare
               U : constant Uncertain_Result := Ricemath_Edl.Parachute.Opening_Load_U (M (1), M (2), M (3), M (4));
               P : constant Result := Ricemath_Edl.Parachute.Opening_Load (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
            begin
               Check_Uncertain (U, P);
            end;
         when "parachute_opening_load_g" =>
            declare
               R : constant Result := Ricemath_Edl.Parachute.Opening_Load_G (D (1), D (2), D (3), D (4), D (5));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_critical_electron_density" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Critical_Electron_Density (D (1));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_debye_length" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Debye_Length (D (1), D (2));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_electron_density" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Electron_Density (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_ionization_fraction" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Ionization_Fraction (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_is_blacked_out" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Is_Blacked_Out (D (1), D (2));
            begin
               Check_Plain (R, Flag);
            end;
         when "plasma_layer_attenuation_db" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Layer_Attenuation_Db (D (1), D (2), D (3), D (4));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_plasma_attenuation_db_per_m" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Plasma_Attenuation_Db_Per_M (D (1), D (2), D (3));
            begin
               Check_Plain (R, Real);
            end;
         when "plasma_plasma_frequency" =>
            declare
               R : constant Result := Ricemath_Edl.Plasma.Plasma_Frequency (D (1));
            begin
               Check_Plain (R, Real);
            end;
         when others =>
            Found := False;
      end case;
   end Dispatch;

end Random_Cases;
