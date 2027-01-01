--  Settings: cited constants that the user can change (spec/settings.md).
--  The defaults come from spec/settings.tsv through tools/gen_ada.py.
with Ricemath_Edl.Settings_Data;

package Ricemath_Edl.Settings is

   type Entry_Value is record
      Value   : Long_Float;
      Std_Dev : Long_Float;
   end record;

   type Settings_Type is array (1 .. Settings_Data.Count) of Entry_Value;

   function Default return Settings_Type;
   --  The built-in defaults.

   function Get (S : Settings_Type; Key : String; Found : out Boolean) return Entry_Value;
   --  A key ending in `_sd` reads the standard deviation of the key before it.

   function Set (S : in out Settings_Type; Key : String; Value : Long_Float;
                 Std_Dev : Long_Float := 0.0) return Result;
   --  Out_Of_Range or Bad_Std_Dev gives an error and changes nothing.

   function Validate (S : Settings_Type) return Result;

   function Info_Count return Natural;
   --  The number of entries of the list of settings.

   function Describe (S : Settings_Type) return String;
   --  One line for each setting: key, value, standard deviation, unit, citation.

end Ricemath_Edl.Settings;
