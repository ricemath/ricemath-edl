--  The call of each function of a random-input table (the body is written by tools/gen_ada_random.py).
package Random_Cases is

   procedure Dispatch (Name : String; Found : out Boolean);
   --  Calls the Ada function that has the C name Name on the current row of Random_Support and
   --  checks it. Found is False when Ada has no such function for the table.

end Random_Cases;
