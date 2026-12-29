--  Uncertain numbers (spec/uncertainty.md): the types and the propagation that all modules use.
package Ricemath_Edl.Uncertainty is

   --  One input of a `_u` form: a value and its standard deviation.
   type Measured is record
      Value   : Long_Float;
      Std_Dev : Long_Float := 0.0;
   end record;
   type Measured_Array is array (Positive range <>) of Measured;

   function Values_Of (M : Measured_Array) return Real_Array;
   function Std_Devs_Of (M : Measured_Array) return Real_Array;

   function Is_Finite (V : Long_Float) return Boolean is
     (V = V and then V in -Long_Float'Last .. Long_Float'Last);

   function Bad_Corr (C : Matrix; N : Positive) return String;
   --  "" when C is a valid correlation matrix of size N; else the reason in plain words.

   type Name_Array is array (Positive range <>) of Names.Bounded_String;
   type Flag_Array is array (Positive range <>) of Boolean;

   function Finish
     (Value : Long_Float; Gradient, Values, Std_Devs : Real_Array; Correlation : Matrix;
      Setting_Variance : Long_Float; Input_Names : Name_Array; Closed_Below : Flag_Array)
      return Uncertain_Result;
   --  Checks the standard deviations and the correlation (1 x 1 means none), then
   --  var = g R g + the variance of the settings. Warning Near_Limit when an input plus or minus
   --  two standard deviations leaves its range (Closed_Below: the range includes 0).

end Ricemath_Edl.Uncertainty;
