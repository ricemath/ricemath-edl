--  Plasma module: thermal ionization, plasma frequency, critical density, Debye length, cold
--  plasma refractive index, attenuation and radio blackout. SI units (K, Pa, 1/m^3, Hz, m); an
--  attenuation is in dB. A function gives a Result; a bad input gives a status, never an exception.
--  Forms: plain, _With (settings of the caller), _U (one Measured for each input) and _Propagate.
with Ricemath_Edl.Settings;
with Ricemath_Edl.Uncertainty; use Ricemath_Edl.Uncertainty;

package Ricemath_Edl.Plasma is

   subtype Settings_Type is Settings.Settings_Type;
   No_Correlation : constant Matrix (1 .. 1, 1 .. 1) := (others => (others => 1.0));

   --  Refractive index: the real and the imaginary part.
   type Index_Result is record
      Status   : Status_Kind := Ok;
      Re, Im   : Long_Float := 0.0;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
   end record;
   type Index_Uncertain is record
      Re, Im : Uncertain_Result;
   end record;

   --  Ionization_Fraction: Saha equation, fraction of ionized gas (1). Inputs: temperature (K),
   --  pressure (Pa), ionization energy (eV), partition ratio (1).
   function Ionization_Fraction (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result;
   function Ionization_Fraction_With (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result;
   function Ionization_Fraction_U (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Measured) return Uncertain_Result;
   function Ionization_Fraction_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Electron_Density in 1/m^3, same inputs.
   function Electron_Density (Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result;
   function Electron_Density_With (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Long_Float) return Result;
   function Electron_Density_U (S : Settings_Type; Temperature, Pressure, Ionization_Energy_Ev, Partition_Ratio : Measured) return Uncertain_Result;
   function Electron_Density_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Plasma_Frequency in Hz from an electron density (1/m^3).
   function Plasma_Frequency (Electron_Density : Long_Float) return Result;
   function Plasma_Frequency_With (S : Settings_Type; Electron_Density : Long_Float) return Result;
   function Plasma_Frequency_U (S : Settings_Type; Electron_Density : Measured) return Uncertain_Result;
   function Plasma_Frequency_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Critical_Electron_Density in 1/m^3 for a frequency (Hz).
   function Critical_Electron_Density (Frequency : Long_Float) return Result;
   function Critical_Electron_Density_With (S : Settings_Type; Frequency : Long_Float) return Result;
   function Critical_Electron_Density_U (S : Settings_Type; Frequency : Measured) return Uncertain_Result;
   function Critical_Electron_Density_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Debye_Length in m from temperature (K) and electron density (1/m^3).
   function Debye_Length (Temperature, Electron_Density : Long_Float) return Result;
   function Debye_Length_With (S : Settings_Type; Temperature, Electron_Density : Long_Float) return Result;
   function Debye_Length_U (S : Settings_Type; Temperature, Electron_Density : Measured) return Uncertain_Result;
   function Debye_Length_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Plasma_Refractive_Index: cold plasma, inputs electron density (1/m^3), frequency (Hz),
   --  collision frequency (1/s).
   function Plasma_Refractive_Index (Electron_Density, Frequency, Collision_Frequency : Long_Float) return Index_Result;
   function Plasma_Refractive_Index_With (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Long_Float) return Index_Result;
   function Plasma_Refractive_Index_U (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Measured) return Index_Uncertain;
   function Plasma_Refractive_Index_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Index_Uncertain;

   --  Plasma_Attenuation_Db_Per_M in dB/m, same inputs.
   function Plasma_Attenuation_Db_Per_M (Electron_Density, Frequency, Collision_Frequency : Long_Float) return Result;
   function Plasma_Attenuation_Db_Per_M_With (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Long_Float) return Result;
   function Plasma_Attenuation_Db_Per_M_U (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency : Measured) return Uncertain_Result;
   function Plasma_Attenuation_Db_Per_M_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Layer_Attenuation_Db in dB: the attenuation over a thickness (m).
   function Layer_Attenuation_Db (Electron_Density, Frequency, Collision_Frequency, Thickness : Long_Float) return Result;
   function Layer_Attenuation_Db_With (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency, Thickness : Long_Float) return Result;
   function Layer_Attenuation_Db_U (S : Settings_Type; Electron_Density, Frequency, Collision_Frequency, Thickness : Measured) return Uncertain_Result;
   function Layer_Attenuation_Db_Propagate (S : Settings_Type; Values, Std_Devs : Real_Array; Correlation : Matrix := No_Correlation) return Uncertain_Result;

   --  Is_Blacked_Out: Value is 1.0 when the frequency is below the plasma frequency, else 0.0.
   function Is_Blacked_Out (Electron_Density, Frequency : Long_Float) return Result;
   function Is_Blacked_Out_With (S : Settings_Type; Electron_Density, Frequency : Long_Float) return Result;

end Ricemath_Edl.Plasma;
