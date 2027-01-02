with Ricemath_Edl; use Ricemath_Edl;
with Ricemath_Edl.Uncertainty; use Ricemath_Edl.Uncertainty;

package Random_Support is

   --  Limits of the random-input test.
   --  Rust value: the limit of the fixture tests of ada/ for a plain function.
   Rust_Value_Limit : constant Long_Float := 1.0E-12;
   --  Rust standard uncertainty: the limit of the fixture tests for a gradient.
   Rust_Std_Dev_Limit : constant Long_Float := 1.0E-9;
   --  A `_u` value and the plain Ada result at the same inputs: the same bits.
   Plain_Form_Limit : constant Long_Float := 0.0;

   Max_Cells : constant := 16;

   type Cell is record
      Kind : Character := ' ';   --  'd' double, 'i' integer, 'u' value and deviation, '-' other
      A, B : Long_Float := 0.0;
      I    : Long_Long_Integer := 0;
   end record;
   type Row_Type is array (1 .. Max_Cells) of Cell;

   type Result_Kind is (Real, Flag);

   Seed : String (1 .. 24) := (others => ' ');
   Seed_Last : Natural := 0;
   Failures : Natural := 0;

   procedure Load_Row (Line : String; Name_First, Name_Last : out Natural; Usable : out Boolean);
   --  Reads the cells of a table line. Usable is False for a cell type that Ada does not read.

   procedure Set_Seed (Text : String);

   function D (N : Positive) return Long_Float;
   function M (N : Positive) return Measured;

   procedure Check_Plain (R : Result; Kind : Result_Kind);
   procedure Check_Uncertain (U : Uncertain_Result; P : Result);

end Random_Support;
