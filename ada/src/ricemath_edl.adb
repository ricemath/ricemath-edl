package body Ricemath_Edl is

   function Message (R : Result) return String is
      Arg : constant String := Names.To_String (R.Argument);
   begin
      case R.Status is
         when Ok => return "ok";
         when Out_Of_Range => return "argument `" & Arg & "` is outside its range";
         when Not_Finite => return "the result is not finite for argument `" & Arg & "`";
         when Bad_Setting => return "setting `" & Arg & "` is not valid";
         when Bad_Std_Dev =>
            return (if Arg = "" then "std_dev is negative, infinite or NaN"
                    else "std_dev of input `" & Arg & "` is negative, infinite or NaN");
         when Bad_Correlation => return "correlation matrix " & Names.To_String (R.Reason);
         when Unavailable => return "unavailable: " & Names.To_String (R.Reason);
      end case;
   end Message;

end Ricemath_Edl;
