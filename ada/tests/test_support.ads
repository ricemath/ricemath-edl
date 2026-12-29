with Ricemath_Edl;

package Test_Support is
   function Repo_File (Path : String) return String;
   --  A path inside the repository (the tests run in ada/; RICEMATH_REPO_ROOT can change it).

   function Split (S : String; Sep : Character) return Ricemath_Edl.Real_Array;
   function Split_Text (S : String; Sep : Character) return Natural;
   function Field (S : String; Sep : Character; N : Positive) return String;
   --  The N-th field of S ("" when there is none).

   function Rel (A, B : Long_Float) return Long_Float;
end Test_Support;
