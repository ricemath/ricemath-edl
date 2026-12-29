--  Parachute module: scalar functions (descent rate, drag area, diameter, filling time, opening load).
--  Units are SI. A function gives a Result; a bad input gives a status, never an exception.
with Ricemath_Edl.Settings;
with Ricemath_Edl.Uncertainty; use Ricemath_Edl.Uncertainty;

package Ricemath_Edl.Parachute is

   function Descent_Rate (Mass, Gravity, Density, Drag_Area : Long_Float) return Result;
   --  v = sqrt (2 m g / (rho CdS)) in m/s.
   function Drag_Area_For_Rate (Mass, Gravity, Density, Rate : Long_Float) return Result;
   --  CdS = 2 m g / (rho v^2) in m^2.
   function Canopy_Diameter (Drag_Area, Drag_Coefficient : Long_Float) return Result;
   --  D = sqrt (4 CdS / (pi Cd)) in m.
   function Filling_Time (Fill_Constant, Nominal_Diameter, Speed : Long_Float) return Result;
   --  t = n D0 / V in s.
   function Opening_Load
     (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor : Long_Float)
      return Result;
   --  F = q CdS Cx X1 in N.
   function Opening_Load_G
     (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass : Long_Float)
      return Result;
   function Opening_Load_G_With
     (S : Settings.Settings_Type;
      Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass : Long_Float)
      return Result;

   --  Uncertain forms: values, standard deviations, optional correlation (Has_Correlation).
   --  The gradient holds the partial derivative of every input.
   No_Correlation : constant Matrix (1 .. 1, 1 .. 1) := (others => (others => 1.0));

   function Descent_Rate_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Drag_Area_For_Rate_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Canopy_Diameter_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Filling_Time_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Opening_Load_Propagate
     (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;
   function Opening_Load_G_Propagate
     (S : Settings.Settings_Type;
      Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation)
      return Uncertain_Result;

   --  The _U forms: one Measured for each input, in the order of the plain function.
   function Descent_Rate_U (Mass, Gravity, Density, Drag_Area : Measured) return Uncertain_Result;
   function Drag_Area_For_Rate_U (Mass, Gravity, Density, Rate : Measured) return Uncertain_Result;
   function Canopy_Diameter_U (Drag_Area, Drag_Coefficient : Measured) return Uncertain_Result;
   function Filling_Time_U (Fill_Constant, Nominal_Diameter, Speed : Measured) return Uncertain_Result;
   function Opening_Load_U
     (Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor : Measured)
      return Uncertain_Result;
   function Opening_Load_G_U
     (S : Settings.Settings_Type;
      Dynamic_Pressure, Drag_Area, Opening_Load_Factor, Load_Reduction_Factor, Mass : Measured)
      return Uncertain_Result;

   --  Deployment limits: Mach number and dynamic pressure (Pa) windows.
   type Deployment_Limits is record
      Mach_Min, Mach_Max : Long_Float;
      Dynamic_Pressure_Min, Dynamic_Pressure_Max : Long_Float;
   end record;
   type Limit_Check is record
      Status : Status_Kind := Ok;
      Mach_Min, Mach_Max, Dynamic_Pressure_Min, Dynamic_Pressure_Max : Boolean := False;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   function All_Within (C : Limit_Check) return Boolean is
     (C.Status = Ok and then C.Mach_Min and then C.Mach_Max and then C.Dynamic_Pressure_Min
      and then C.Dynamic_Pressure_Max);
   function Within_Deployment_Limits
     (Mach, Dynamic_Pressure : Long_Float; Limits : Deployment_Limits) return Limit_Check;

   --  Wind drift of a descent through layers: heights (m), descent rates (m/s), wind east and
   --  north (m/s). Result: drift east and north (m) and the time (s).
   type Wind_Drift_Result is record
      Status : Status_Kind := Ok;
      East, North, Time : Long_Float := 0.0;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   function Wind_Drift
     (Layer_Heights, Descent_Rates, Wind_East, Wind_North : Real_Array) return Wind_Drift_Result;

   --  Landing ellipse of a 2 x 2 covariance (m^2) and a factor k: axes (m), angle (rad) and the
   --  share of the distribution inside (1).
   type Ellipse_Result is record
      Status : Status_Kind := Ok;
      Major, Minor, Angle, Share_Inside : Long_Float := 0.0;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   function Landing_Ellipse (Covariance : Matrix; K : Long_Float) return Ellipse_Result;

end Ricemath_Edl.Parachute;
