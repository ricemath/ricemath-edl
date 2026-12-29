with Ada.Environment_Variables;

package body Test_Support is

   function Repo_File (Path : String) return String is
      Root : constant String :=
        (if Ada.Environment_Variables.Exists ("RICEMATH_REPO_ROOT")
         then Ada.Environment_Variables.Value ("RICEMATH_REPO_ROOT") else "..");
   begin
      return Root & "/" & Path;
   end Repo_File;

   function Split_Text (S : String; Sep : Character) return Natural is
      N : Natural := 0;
   begin
      if S = "" then
         return 0;
      end if;
      for C of S loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N + 1;
   end Split_Text;

   function Field (S : String; Sep : Character; N : Positive) return String is
      Start : Positive := S'First;
      K : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = Sep then
            if K = N then
               return S (Start .. I - 1);
            end if;
            K := K + 1;
            Start := I + 1;
         end if;
      end loop;
      if K = N and then S /= "" then
         return S (Start .. S'Last);
      end if;
      return "";
   end Field;

   function Split (S : String; Sep : Character) return Ricemath_Edl.Real_Array is
      R : Ricemath_Edl.Real_Array (1 .. Split_Text (S, Sep));
   begin
      for I in R'Range loop
         R (I) := Long_Float'Value (Field (S, Sep, I));
      end loop;
      return R;
   end Split;

   function Rel (A, B : Long_Float) return Long_Float is
     (abs (A - B) / Long_Float'Max (abs B, Long_Float'Model_Small));

end Test_Support;
