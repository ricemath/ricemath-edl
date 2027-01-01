with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;

package body Ricemath_Edl.Settings is

   package D renames Ricemath_Edl.Settings_Data;

   function Default return Settings_Type is
      S : Settings_Type;
   begin
      for I in S'Range loop
         S (I) := (D.Table (I).Default, D.Table (I).Std_Dev);
      end loop;
      return S;
   end Default;

   function Index (Key : String) return Natural is
   begin
      for I in D.Table'Range loop
         if D.Table (I).Key.all = Key then
            return I;
         end if;
      end loop;
      return 0;
   end Index;

   function Get (S : Settings_Type; Key : String; Found : out Boolean) return Entry_Value is
      Sd : constant Boolean := Key'Length > 3 and then Key (Key'Last - 2 .. Key'Last) = "_sd";
      I  : constant Natural := (if Sd then Index (Key (Key'First .. Key'Last - 3)) else Index (Key));
   begin
      Found := I /= 0;
      if I = 0 then
         return (0.0, 0.0);
      elsif Sd then
         return (S (I).Std_Dev, 0.0);
      else
         return S (I);
      end if;
   end Get;

   function Fail (Kind : Status_Kind; Arg : String) return Result is
   begin
      return (Status => Kind, Value => 0.0, Argument => Names.To_Bounded_String (Arg),
              Reason => Names.Null_Bounded_String);
   end Fail;

   function Finite (V : Long_Float) return Boolean is
     (V = V and then V in -Long_Float'Last .. Long_Float'Last);

   function Set (S : in out Settings_Type; Key : String; Value : Long_Float;
                 Std_Dev : Long_Float := 0.0) return Result is
      I : constant Natural := Index (Key);
   begin
      if I = 0 then
         return Fail (Bad_Setting, Key);
      end if;
      if not Finite (Value) or else Value < D.Table (I).Min
        or else (Value = D.Table (I).Min and then D.Table (I).Min = 0.0)
        or else Value > D.Table (I).Max
      then
         return Fail (Out_Of_Range, Key);
      end if;
      if not Finite (Std_Dev) or else Std_Dev < 0.0 then
         return Fail (Bad_Std_Dev, Key);
      end if;
      S (I) := (Value, Std_Dev);
      return (Status => Ok, Value => Value, others => <>);
   end Set;

   function Info_Count return Natural is (D.Count);

   function Validate (S : Settings_Type) return Result is
   begin
      for I in S'Range loop
         if not Finite (S (I).Value) or else S (I).Value <= D.Table (I).Min
           or else S (I).Value > D.Table (I).Max
           or else not Finite (S (I).Std_Dev) or else S (I).Std_Dev < 0.0
         then
            return Fail (Bad_Setting, D.Table (I).Key.all);
         end if;
      end loop;
      return (Status => Ok, others => <>);
   end Validate;

   function Img (V : Long_Float) return String is
     (Ada.Strings.Fixed.Trim (Long_Float'Image (V), Ada.Strings.Left));

   function Describe (S : Settings_Type) return String is
      NL   : constant Character := Ada.Characters.Latin_1.LF;
      Text : Ada.Strings.Unbounded.Unbounded_String;
   begin
      for I in S'Range loop
         Ada.Strings.Unbounded.Append
           (Text,
            D.Table (I).Key.all & ": " & Img (S (I).Value) & " +/- " & Img (S (I).Std_Dev) & " "
            & D.Table (I).Unit.all & " (" & D.Table (I).Citation.all & ")" & NL);
      end loop;
      return Ada.Strings.Unbounded.To_String (Text);
   end Describe;

end Ricemath_Edl.Settings;
