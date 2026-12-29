with Ada.Text_IO;
with Ricemath_Edl;           use Ricemath_Edl;
with Ricemath_Edl.Parachute;

procedure Example is
   R : constant Result := Parachute.Descent_Rate (100.0, 9.80665, 1.225, 40.0);
   B : constant Result := Parachute.Descent_Rate (-1.0, 9.80665, 1.225, 40.0);
   U : constant Uncertain_Result :=
     Parachute.Descent_Rate_Propagate ([100.0, 9.80665, 1.225, 40.0], [1.0, 0.0, 0.01, 0.5]);
begin
   Ada.Text_IO.Put_Line ("descent rate:" & Long_Float'Image (R.Value));
   Ada.Text_IO.Put_Line ("error: " & Message (B));
   Ada.Text_IO.Put_Line ("uncertain:" & Long_Float'Image (U.Value) & " +/-" & Long_Float'Image (U.Std_Dev));
end Example;
