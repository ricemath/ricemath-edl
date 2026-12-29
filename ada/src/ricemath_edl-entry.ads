--  Entry module: ballistic and lifting entry, peak deceleration, equilibrium glide, the planar
--  equations of motion and the entry corridor. SI units; a flight path angle is negative below the
--  horizon. The unit is named Entry_Dynamics because `Entry` is a reserved word of Ada; its file is
--  ricemath_edl-entry.ads (see the Naming package of ricemath_edl.gpr). A function gives a result
--  record, and a bad input gives a status, never an exception. Forms: plain, _With (settings of the
--  caller), _U (one Measured for each input) and _Propagate.
with Ricemath_Edl.Settings;
with Ricemath_Edl.Uncertainty; use Ricemath_Edl.Uncertainty;

package Ricemath_Edl.Entry_Dynamics is

   subtype Settings_Type is Settings.Settings_Type;
   No_Correlation : constant Matrix (1 .. 1, 1 .. 1) := (others => (others => 1.0));

   --  Ballistic_Coefficient in kg/m^2 from mass (kg), drag coefficient (1) and area (m^2).
   function Ballistic_Coefficient (Mass, Drag_Coefficient, Area : Long_Float) return Result;
   function Ballistic_Coefficient_U (Mass, Drag_Coefficient, Area : Measured) return Uncertain_Result;
   function Ballistic_Coefficient_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Ballistic_Entry_Speed in m/s on a straight entry. Inputs: entry speed (m/s), entry angle
   --  (rad, from -pi/2 up to, not including, 0), density (kg/m^3), scale height (m), ballistic
   --  coefficient (kg/m^2).
   function Ballistic_Entry_Speed (Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient : Long_Float) return Result;
   function Ballistic_Entry_Speed_U (Entry_Speed, Entry_Angle, Density, Scale_Height, Ballistic_Coefficient : Measured) return Uncertain_Result;
   function Ballistic_Entry_Speed_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Ballistic_Peak_Deceleration in m/s^2 from entry speed (m/s), entry angle (rad) and scale height (m).
   function Ballistic_Peak_Deceleration (Entry_Speed, Entry_Angle, Scale_Height : Long_Float) return Result;
   function Ballistic_Peak_Deceleration_U (Entry_Speed, Entry_Angle, Scale_Height : Measured) return Uncertain_Result;
   function Ballistic_Peak_Deceleration_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Ballistic_Peak_Deceleration_G: the same in units of standard gravity (setting standard_gravity).
   function Ballistic_Peak_Deceleration_G (Entry_Speed, Entry_Angle, Scale_Height : Long_Float) return Result;
   function Ballistic_Peak_Deceleration_G_With (S : Settings_Type; Entry_Speed, Entry_Angle, Scale_Height : Long_Float) return Result;
   function Ballistic_Peak_Deceleration_G_U (S : Settings_Type; Entry_Speed, Entry_Angle, Scale_Height : Measured) return Uncertain_Result;
   function Ballistic_Peak_Deceleration_G_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Ballistic_Peak_Density in kg/m^3 from ballistic coefficient (kg/m^2), entry angle (rad), scale height (m).
   function Ballistic_Peak_Density (Ballistic_Coefficient, Entry_Angle, Scale_Height : Long_Float) return Result;
   function Ballistic_Peak_Density_U (Ballistic_Coefficient, Entry_Angle, Scale_Height : Measured) return Uncertain_Result;
   function Ballistic_Peak_Density_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Ballistic_Peak_Speed in m/s at the peak: the entry speed (m/s) times exp(-1/2).
   function Ballistic_Peak_Speed (Entry_Speed : Long_Float) return Result;
   function Ballistic_Peak_Speed_U (Entry_Speed : Measured) return Uncertain_Result;
   function Ballistic_Peak_Speed_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Ballistic_Peak_With_Surface: the peak when the ground density (kg/m^3) may be reached first.
   --  Reached is True when the peak density is at or below the surface density.
   type Peak_Result is record
      Status       : Status_Kind := Ok;
      Reached      : Boolean := False;
      Density      : Long_Float := 0.0;  --  kg/m^3
      Speed        : Long_Float := 0.0;  --  m/s
      Deceleration : Long_Float := 0.0;  --  m/s^2
      Argument     : Names.Bounded_String := Names.Null_Bounded_String;
      Reason       : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   function Ballistic_Peak_With_Surface (Entry_Speed, Entry_Angle, Surface_Density, Scale_Height, Ballistic_Coefficient : Long_Float) return Peak_Result;

   --  Glide_Speed in m/s of the equilibrium glide. Inputs: radius (m), gravity (m/s^2), density
   --  (kg/m^3), ballistic coefficient (kg/m^2), lift to drag ratio (1), bank angle (rad, -pi to pi).
   function Glide_Speed (Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank : Long_Float) return Result;
   function Glide_Speed_U (Radius, Gravity, Density, Ballistic_Coefficient, Ld, Bank : Measured) return Uncertain_Result;
   function Glide_Speed_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Glide_Range in m. Inputs: radius (m), gravity (m/s^2), speed (m/s, below sqrt(g r)), lift to drag ratio (1).
   function Glide_Range (Radius, Gravity, Speed, Ld : Long_Float) return Result;
   function Glide_Range_U (Radius, Gravity, Speed, Ld : Measured) return Uncertain_Result;
   function Glide_Range_Propagate (Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  The planar equations of motion. State: radius (m), angle (rad), speed (m/s), flight path angle (rad).
   --  These three have the plain form only; for an uncertainty, call them for each draw of the inputs.
   subtype State_Array is Real_Array (1 .. 4);
   type Rates_Result is record
      Status   : Status_Kind := Ok;
      Rates    : State_Array := (others => 0.0);
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   function Entry_Rates (State : Real_Array; Density, Ballistic_Coefficient, Ld, Bank, Mu : Long_Float) return Rates_Result;
   --  Time derivatives of the state; Mu is the gravitational parameter (m^3/s^2).

   type Entry_Model is record
      Mu, Planet_Radius, Surface_Density, Scale_Height, Ballistic_Coefficient, Ld, Bank : Long_Float;
   end record;

   type End_Reason is (Ground, Left_Atmosphere, Step_Limit);
   type Entry_Outcome is record
      Status                       : Status_Kind := Ok;
      Reason_Of_End                : End_Reason := Step_Limit;
      Steps                        : Natural := 0;
      Time                         : Long_Float := 0.0;
      State                        : State_Array := (others => 0.0);
      Stored                       : Natural := 0;
      Peak_Deceleration            : Long_Float := 0.0;
      Peak_Deceleration_Height     : Long_Float := 0.0;
      Peak_Dynamic_Pressure        : Long_Float := 0.0;
      Peak_Dynamic_Pressure_Height : Long_Float := 0.0;
      Argument                     : Names.Bounded_String := Names.Null_Bounded_String;
      Reason                       : Names.Bounded_String := Names.Null_Bounded_String;
   end record;

   function Integrate_Entry
     (Model : Entry_Model; Start : Real_Array; Step : Long_Float; Max_Steps : Natural;
      Top_Height : Long_Float; Store_Every : Natural; Path : in out Matrix) return Entry_Outcome;
   --  Fourth order Runge-Kutta. Path has one row (time, radius, angle, speed, flight path angle)
   --  for each stored point; it may have 0 rows. Rows beyond its length are not stored.

   type Corridor_Search is record
      Entry_Speed, Top_Height, Step : Long_Float;
      Max_Steps                     : Natural;
      Deceleration_Limit            : Long_Float;
      Steep_First, Steep_Second     : Long_Float;
      Shallow_First, Shallow_Second : Long_Float;
      Tolerance                     : Long_Float;
   end record;
   type Corridor_Result is record
      Status      : Status_Kind := Ok;
      Steepest    : Long_Float := 0.0;
      Shallowest  : Long_Float := 0.0;
      Argument    : Names.Bounded_String := Names.Null_Bounded_String;
      Reason      : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   function Entry_Corridor (Model : Entry_Model; Search : Corridor_Search) return Corridor_Result;
   --  The steepest and shallowest entry angle (rad) of the corridor, by bisection.

end Ricemath_Edl.Entry_Dynamics;
