with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Ricemath_Edl;         use Ricemath_Edl;
with Ricemath_Edl.Plasma;  use Ricemath_Edl.Plasma;
with Ricemath_Edl.Settings;
with Test_Support;         use Test_Support;

package body Plasma_Tests is

   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("plasma"));

   --  Value, gradient and standard deviation of the function Name with the settings S.
   procedure Run
     (S : Settings.Settings_Type; Name : String; X : Real_Array;
      Value : out Long_Float; Grad : out Real_Array; Std_Dev : out Long_Float;
      Plain_Value : out Long_Float)
   is
      Z : constant Real_Array (X'Range) := (others => 0.0);
      U : Uncertain_Result;
      R : Result;
   begin
      if Name = "ionization_fraction" then
         R := Ionization_Fraction_With (S, X (1), X (2), X (3), X (4));
         U := Ionization_Fraction_Propagate (S, X, Z);
      elsif Name = "electron_density" then
         R := Electron_Density_With (S, X (1), X (2), X (3), X (4));
         U := Electron_Density_Propagate (S, X, Z);
      elsif Name = "plasma_frequency" then
         R := Plasma_Frequency_With (S, X (1));
         U := Plasma_Frequency_Propagate (S, X, Z);
      elsif Name = "critical_electron_density" then
         R := Critical_Electron_Density_With (S, X (1));
         U := Critical_Electron_Density_Propagate (S, X, Z);
      elsif Name = "debye_length" then
         R := Debye_Length_With (S, X (1), X (2));
         U := Debye_Length_Propagate (S, X, Z);
      elsif Name = "plasma_attenuation_db_per_m" then
         R := Plasma_Attenuation_Db_Per_M_With (S, X (1), X (2), X (3));
         U := Plasma_Attenuation_Db_Per_M_Propagate (S, X, Z);
      elsif Name = "layer_attenuation_db" then
         R := Layer_Attenuation_Db_With (S, X (1), X (2), X (3), X (4));
         U := Layer_Attenuation_Db_Propagate (S, X, Z);
      else
         declare
            I : constant Index_Result := Plasma_Refractive_Index_With (S, X (1), X (2), X (3));
            P : constant Index_Uncertain := Plasma_Refractive_Index_Propagate (S, X, Z);
            Re : constant Boolean := Name = "plasma_refractive_index_re";
         begin
            R := (Status => I.Status, Value => (if Re then I.Re else I.Im), others => <>);
            U := (if Re then P.Re else P.Im);
         end;
      end if;
      Assert (R.Status = Ok and then U.Status = Ok, Name & ": status");
      Value := U.Value;
      Plain_Value := R.Value;
      Grad := U.Gradient (Grad'Range);
      Std_Dev := U.Std_Dev;
   end Run;

   --  Replay of tests/data/plasma.tsv, read in place: the data of the Rust, C, Python and JS tests.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      Plain_Rows, Setting_Rows : Natural := 0;
      HT : constant Character := Ada.Characters.Latin_1.HT;
      Keys : constant array (1 .. 6) of access constant String :=
        (new String'("vacuum_permittivity"), new String'("constants.electron_mass"),
         new String'("constants.elementary_charge"), new String'("constants.boltzmann_constant"),
         new String'("constants.planck_constant"), new String'("constants.speed_of_light"));
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Repo_File ("tests/data/plasma.tsv"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
            Name : constant String := Field (Line, HT, 1);
            X : constant Real_Array := Split (Field (Line, HT, 2), ',');
            Want : constant String := Field (Line, HT, 3);
            Grad : constant String := Field (Line, HT, 4);
            V, Sd, P : Long_Float;
            G : Real_Array (1 .. 4);
         begin
            if Name'Length > 8 and then Name (Name'First .. Name'First + 7) = "setting_" then
               declare
                  W : constant Real_Array := Split (Grad, ',');
               begin
                  for I in W'Range loop
                     declare
                        S : Settings.Settings_Type := Settings.Default;
                        Found : Boolean;
                     begin
                        --  A standard deviation 1 on the number I only; the others have 0.
                        for J in Keys'Range loop
                           declare
                              D : constant Settings.Entry_Value := Settings.Get (S, Keys (J).all, Found);
                              Dummy : constant Result :=
                                Settings.Set (S, Keys (J).all, D.Value, (if J = I then 1.0 else 0.0));
                           begin
                              Assert (Dummy.Status = Ok, "set std_dev");
                           end;
                        end loop;
                        Run (S, Name (Name'First + 8 .. Name'Last), X, V, G, Sd, P);
                        Assert (Rel (V, Long_Float'Value (Want)) < 1.0E-12, Name & ": value");
                        Assert (abs (Sd - abs W (I)) <= 1.0E-9 * Long_Float'Max (abs W (I), 1.0E-300),
                                Name & ": setting partial" & I'Image);
                     end;
                  end loop;
                  Setting_Rows := Setting_Rows + 1;
               end;
            elsif Name'Length > 6 and then Name (Name'First .. Name'First + 5) = "check_" then
               null;
            elsif Name /= "" and then Name (Name'First) /= '#' then
               declare
                  W : constant Real_Array := Split (Grad, ',');
                  GN : Real_Array (1 .. W'Length);
               begin
                  Run (Settings.Default, Name, X, V, G, Sd, P);
                  Assert (V = P, Name & ": propagate value bits");
                  GN := G (1 .. W'Length);
                  Assert (Rel (V, Long_Float'Value (Want)) < 1.0E-12, Name & ": value");
                  for I in W'Range loop
                     Assert (Rel (GN (I), W (I)) < 1.0E-9, Name & ": gradient" & I'Image);
                  end loop;
                  Plain_Rows := Plain_Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Plain_Rows >= 25 and then Setting_Rows >= 12, "rows of plasma.tsv missing");
   end Replay;

   --  One invalid input for each function.
   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Bad (R : Result; Arg : String) is
      begin
         Assert (R.Status = Out_Of_Range, Arg & ": status");
         Assert (Names.To_String (R.Argument) = Arg, Arg & ": argument");
      end Bad;
      I : constant Index_Result := Plasma_Refractive_Index (1.0E18, -1.0, 0.0);
   begin
      Bad (Ionization_Fraction (-1.0, 1.0E5, 14.5, 2.0), "temperature");
      Bad (Electron_Density (8000.0, 0.0, 14.5, 2.0), "pressure");
      Bad (Plasma_Frequency (-1.0), "electron_density");
      Bad (Critical_Electron_Density (0.0), "frequency");
      Bad (Debye_Length (6000.0, 0.0), "electron_density");
      Assert (I.Status = Out_Of_Range and then Names.To_String (I.Argument) = "frequency", "index");
      Bad (Plasma_Attenuation_Db_Per_M (1.0E18, 1.0E9, -1.0), "collision_frequency");
      Bad (Layer_Attenuation_Db (1.0E18, 1.0E9, 1.0E9, -1.0), "thickness");
      Bad (Is_Blacked_Out (1.0E18, 0.0), "frequency");
      Assert (Is_Blacked_Out (1.0E18, 1.0E6).Value = 1.0, "blacked out");
      Assert (Is_Blacked_Out (1.0E10, 1.0E10).Value = 0.0, "not blacked out");
      declare
         S : Settings.Settings_Type := Settings.Default;
      begin
         S (2).Value := -1.0;
         Assert (Plasma_Frequency_With (S, 1.0E18).Status = Bad_Setting, "bad setting");
      end;
      Assert (Plasma_Frequency_Propagate (Settings.Default, [1.0E18], [-1.0]).Status = Bad_Std_Dev,
              "negative std_dev");
      Assert (Debye_Length_U (Settings.Default, (6000.0, 10.0), (1.0E18, 1.0E16)).Std_Dev > 0.0,
              "_u form");
   end Invalid;

   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Replay'Access, "replay of tests/data/plasma.tsv");
      AUnit.Test_Cases.Registration.Register_Routine (T, Invalid'Access, "one invalid input for each function");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;

end Plasma_Tests;
