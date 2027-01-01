with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Random_Support is

   function To_Double is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Row : Row_Type;
   Count : Natural := 0;
   Text : String (1 .. 8192);
   Text_Last : Natural := 0;
   Function_Name : String (1 .. 128);
   Function_Last : Natural := 0;

   function Hex (S : String) return Long_Float is
     (To_Double (Interfaces.Unsigned_64'Value ("16#" & S & "#")));

   procedure Set_Seed (Text : String) is
   begin
      Seed_Last := Natural'Min (Text'Length, Seed'Length);
      Seed (1 .. Seed_Last) := Text (Text'First .. Text'First + Seed_Last - 1);
   end Set_Seed;

   procedure Load_Row (Line : String; Name_First, Name_Last : out Natural; Usable : out Boolean) is
      Start : Positive := Line'First;
      Field_No : Natural := 0;
   begin
      Usable := True;
      Count := 0;
      Text_Last := Natural'Min (Line'Length, Text'Length);
      Text (1 .. Text_Last) := Line (Line'First .. Line'First + Text_Last - 1);
      Name_First := Line'First;
      Name_Last := Line'First - 1;
      for I in Line'First .. Line'Last + 1 loop
         if I = Line'Last + 1 or else Line (I) = ASCII.HT then
            declare
               F : constant String := Line (Start .. I - 1);
            begin
               if Field_No = 0 then
                  Name_Last := I - 1;
                  Function_Last := Natural'Min (F'Length, Function_Name'Length);
                  Function_Name (1 .. Function_Last) := F (F'First .. F'First + Function_Last - 1);
               elsif Count >= Max_Cells then
                  Usable := False;
               else
                  Count := Count + 1;
                  if F'Length = 18 and then F (F'First .. F'First + 1) = "d:" then
                     Row (Count) := (Kind => 'd', A => Hex (F (F'First + 2 .. F'Last)), others => <>);
                  elsif F'Length > 2 and then F (F'First .. F'First + 1) = "i:" then
                     Row (Count) := (Kind => 'i', I => Long_Long_Integer'Value (F (F'First + 2 .. F'Last)),
                                     others => <>);
                  elsif F'Length = 37 and then F (F'First .. F'First + 1) = "u:" then
                     Row (Count) := (Kind => 'u', A => Hex (F (F'First + 4 .. F'First + 19)),
                                     B => Hex (F (F'First + 23 .. F'Last)), others => <>);
                  else
                     Row (Count) := (Kind => '-', others => <>);
                     Usable := False;
                  end if;
               end if;
               Field_No := Field_No + 1;
               Start := I + 1;
            end;
         end if;
      end loop;
   end Load_Row;

   function D (N : Positive) return Long_Float is (Row (N).A);
   function M (N : Positive) return Measured is (Value => Row (N).A, Std_Dev => Row (N).B);

   function Close (A, B, Limit : Long_Float) return Boolean is
     (A = B or else abs (A - B) <= Limit * Long_Float'Max (abs B, Long_Float'Model_Small));

   procedure Fail (Ada_Text, Rust_Text, Why : String) is
   begin
      Failures := Failures + 1;
      if Failures <= 5 then
         Ada.Text_IO.Put_Line ("random input FAILED: seed " & Seed (1 .. Seed_Last)
                               & ", function " & Function_Name (1 .. Function_Last) & ": " & Why);
         Ada.Text_IO.Put_Line ("  inputs and Rust result (table line): " & Text (1 .. Text_Last));
         Ada.Text_IO.Put_Line ("  Ada result: " & Ada_Text);
         Ada.Text_IO.Put_Line ("  Rust result: " & Rust_Text);
         Ada.Text_IO.Put_Line ("  repeat with RICEMATH_RANDOM_SEED=" & Seed (1 .. Seed_Last));
      end if;
   end Fail;

   procedure Check_Plain (R : Result; Kind : Result_Kind) is
      Want : constant Cell := Row (Count);
   begin
      if R.Status /= Ok then
         Fail ("status " & R.Status'Image, "a value", "Ada gives an error");
      elsif Kind = Flag then
         if Want.Kind /= 'i' or else Long_Long_Integer (R.Value) /= Want.I then
            Fail (R.Value'Image, Want.I'Image, "flag differs");
         end if;
      elsif Want.Kind /= 'd' or else not Close (R.Value, Want.A, Rust_Value_Limit) then
         Fail (R.Value'Image, Want.A'Image, "value differs by more than" & Rust_Value_Limit'Image);
      end if;
   end Check_Plain;

   procedure Check_Uncertain (U : Uncertain_Result; P : Result) is
      Want : constant Cell := Row (Count);
   begin
      if U.Status /= Ok or else P.Status /= Ok then
         Fail ("status " & U.Status'Image & " / plain " & P.Status'Image, "a value", "Ada gives an error");
      elsif not Close (U.Value, P.Value, Plain_Form_Limit) then
         Fail (U.Value'Image, P.Value'Image, "the _u value is not the plain Ada result");
      elsif Want.Kind /= 'u' or else not Close (U.Value, Want.A, Rust_Value_Limit) then
         Fail (U.Value'Image, Want.A'Image, "value differs by more than" & Rust_Value_Limit'Image);
      elsif not Close (U.Std_Dev, Want.B, Rust_Std_Dev_Limit) then
         Fail (U.Std_Dev'Image, Want.B'Image,
               "standard uncertainty differs by more than" & Rust_Std_Dev_Limit'Image);
      end if;
   end Check_Uncertain;

end Random_Support;
