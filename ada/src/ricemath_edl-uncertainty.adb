with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Edl.Uncertainty is

   function Values_Of (M : Measured_Array) return Real_Array is
     ([for I in M'Range => M (I).Value]);
   function Std_Devs_Of (M : Measured_Array) return Real_Array is
     ([for I in M'Range => M (I).Std_Dev]);

   --  Check a correlation matrix: size, unit diagonal, symmetry, range and positive semidefinite
   --  (elimination with a small tolerance).
   function Bad_Corr (C : Matrix; N : Positive) return String is
      M : Matrix (1 .. N, 1 .. N);
   begin
      if C'Length (1) /= N or else C'Length (2) /= N then
         return "has the wrong size";
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            M (I, J) := C (C'First (1) + I - 1, C'First (2) + J - 1);
            if not Is_Finite (M (I, J)) or else abs M (I, J) > 1.0 then
               return "has an entry outside -1 to 1";
            end if;
         end loop;
      end loop;
      for I in 1 .. N loop
         if M (I, I) /= 1.0 then
            return "has a diagonal other than 1";
         end if;
         for J in I + 1 .. N loop
            if M (I, J) /= M (J, I) then
               return "is not symmetric";
            end if;
         end loop;
      end loop;
      for K in 1 .. N loop
         if M (K, K) < -1.0E-12 then
            return "is not positive semidefinite";
         end if;
         if M (K, K) > 1.0E-12 then
            for I in K + 1 .. N loop
               declare
                  Fac : constant Long_Float := M (I, K) / M (K, K);
               begin
                  for J in K .. N loop
                     M (I, J) := M (I, J) - Fac * M (K, J);
                  end loop;
               end;
            end loop;
         end if;
      end loop;
      return "";
   end Bad_Corr;

   function Correlation_At
     (Correlation : Matrix; Use_Corr : Boolean; I, J : Positive) return Long_Float
   is
   begin
      if I = J then
         return 1.0;
      elsif Use_Corr then
         return Correlation (Correlation'First (1) + I - 1, Correlation'First (2) + J - 1);
      end if;
      return 0.0;
   end Correlation_At;

   function Sum_Variance
     (Gradient, Std_Devs : Real_Array; Correlation : Matrix; N : Positive;
      Use_Corr : Boolean; Scale, Initial : Long_Float) return Long_Float
   is
      Var : Long_Float := Initial;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Rho : constant Long_Float := Correlation_At (Correlation, Use_Corr, I, J);
            begin
               if Std_Devs (Std_Devs'First + I - 1) /= 0.0
                 and then Std_Devs (Std_Devs'First + J - 1) /= 0.0 and then Rho /= 0.0
               then
                  if Scale = 0.0 then
                     Var := Var + Gradient (Gradient'First + I - 1)
                       * Gradient (Gradient'First + J - 1)
                       * Std_Devs (Std_Devs'First + I - 1)
                       * Std_Devs (Std_Devs'First + J - 1) * Rho;
                  else
                     Var := Var + (Gradient (Gradient'First + I - 1)
                       * Std_Devs (Std_Devs'First + I - 1) / Scale)
                       * (Gradient (Gradient'First + J - 1)
                       * Std_Devs (Std_Devs'First + J - 1) / Scale) * Rho;
                  end if;
               end if;
            end;
         end loop;
      end loop;
      return Var;
   end Sum_Variance;

   function Uncertainty_Scale
     (Gradient, Std_Devs : Real_Array; N : Positive; Valid : out Boolean) return Long_Float
   is
      Scale : Long_Float := 0.0;
   begin
      Valid := True;
      for I in 1 .. N loop
         declare
            Contribution : constant Long_Float := Gradient (Gradient'First + I - 1)
              * Std_Devs (Std_Devs'First + I - 1);
         begin
            if not Is_Finite (Contribution) then
               Valid := False;
               return 0.0;
            end if;
            Scale := Long_Float'Max (Scale, abs Contribution);
         end;
      end loop;
      return Scale;
   end Uncertainty_Scale;

   function Finish
     (Value : Long_Float; Gradient, Values, Std_Devs : Real_Array; Correlation : Matrix;
      Setting_Variance : Long_Float; Input_Names : Name_Array; Closed_Below : Flag_Array)
      return Uncertain_Result
   is
      N : constant Positive := Values'Length;
      R : Uncertain_Result;
      Var : Long_Float := Setting_Variance;
      Use_Corr : constant Boolean := Correlation'Length (1) /= 1 or else Correlation'Length (2) /= 1
        or else N = 1;
      function Sd (I : Positive) return Long_Float is (Std_Devs (Std_Devs'First + I - 1));
   begin
      R.Count := N;
      R.Value := Value;
      if Std_Devs'Length /= N then
         R.Status := Bad_Std_Dev;
         return R;
      end if;
      for I in 1 .. N loop
         if not Is_Finite (Sd (I)) or else Sd (I) < 0.0 then
            R.Status := Bad_Std_Dev;
            R.Argument := Input_Names (Input_Names'First + I - 1);
            return R;
         end if;
      end loop;
      if Use_Corr then
         declare
            Why : constant String := Bad_Corr (Correlation, N);
         begin
            if Why /= "" then
               R.Status := Bad_Correlation;
               R.Reason := Names.To_Bounded_String (Why);
               return R;
            end if;
         end;
      end if;
      Var := Sum_Variance (Gradient, Std_Devs, Correlation, N, Use_Corr, 0.0, Setting_Variance);
      if Is_Finite (Var) then
         R.Std_Dev := Ada.Numerics.Long_Elementary_Functions.Sqrt (Long_Float'Max (Var, 0.0));
      else
         declare
            Scale_Valid : Boolean;
            Scale : constant Long_Float := Uncertainty_Scale (Gradient, Std_Devs, N, Scale_Valid);
         begin
            if not Scale_Valid or else Scale = 0.0 then
               R.Status := Unavailable;
               R.Reason := Names.To_Bounded_String ("the uncertainty is not finite");
               return R;
            end if;
            Var := Sum_Variance (Gradient, Std_Devs, Correlation, N, Use_Corr, Scale,
                                 Setting_Variance / Scale / Scale);
            if not Is_Finite (Var) then
               R.Status := Unavailable;
               R.Reason := Names.To_Bounded_String ("the uncertainty is not finite");
               return R;
            end if;
            R.Std_Dev := Scale * Ada.Numerics.Long_Elementary_Functions.Sqrt (Long_Float'Max (Var, 0.0));
         end;
      end if;
      R.Gradient (1 .. N) := Gradient (Gradient'First .. Gradient'First + N - 1);
      for I in 1 .. N loop
         declare
            V : constant Long_Float := Values (Values'First + I - 1);
            Low : constant Long_Float := V - 2.0 * Sd (I);
         begin
            if (if Closed_Below (Closed_Below'First + I - 1) then Low < 0.0 else Low <= 0.0) then
               R.Warning := Near_Limit;
               R.Argument := Input_Names (Input_Names'First + I - 1);
            end if;
         end;
      end loop;
      return R;
   end Finish;

end Ricemath_Edl.Uncertainty;
