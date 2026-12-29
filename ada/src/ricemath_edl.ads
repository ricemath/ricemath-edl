--  Entry, descent and landing mathematics. Written in Ada from the formulas; no binding.
with Ada.Strings.Bounded;

package Ricemath_Edl is

   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (64);

   type Status_Kind is
     (Ok, Out_Of_Range, Not_Finite, Bad_Setting, Bad_Std_Dev, Bad_Correlation, Unavailable);

   --  Each function gives this record. It raises no exception for a bad input.
   type Result is record
      Status   : Status_Kind := Ok;
      Value    : Long_Float := 0.0;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
   end record;

   function Is_Ok (R : Result) return Boolean is (R.Status = Ok);

   function Message (R : Result) return String;
   --  The plain words of an error: "argument `mass` is outside its range".

   type Real_Array is array (Positive range <>) of Long_Float;
   type Matrix is array (Positive range <>, Positive range <>) of Long_Float;

   Max_Inputs : constant := 6;
   Max_Gradient : constant := 10;  --  the most inputs of one function (Fay and Riddell)

   --  Result of a _propagate form.
   type Warning_Kind is (None, Near_Limit, Outside_Calibration);
   type Uncertain_Result is record
      Status   : Status_Kind := Ok;
      Value    : Long_Float := 0.0;
      Std_Dev  : Long_Float := 0.0;
      Warning  : Warning_Kind := None;
      Count    : Natural := 0;
      Gradient : Real_Array (1 .. Max_Gradient) := (others => 0.0);
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
   end record;

   --  The machine epsilon of the library; never Long_Float'Epsilon.
   Machine_Epsilon : constant Long_Float := Long_Float'Model_Epsilon;

end Ricemath_Edl;
