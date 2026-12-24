--  Numbers with an uncertainty: Measured inputs, Output results with a Note,
--  and the propagation of standard deviations through a gradient. Plain calls
--  do not use this unit. SPARK_Mode is Off: float arithmetic is not proved.
generic
   type Real is digits <>;
package Ricemath_Orbit.Uncertain with SPARK_Mode => Off is

   Max_Inputs : constant := 6;

   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;
   --  A value with its standard deviation; Std_Dev = 0.0 is an exact input.

   Unavailable_Error : exception;
   --  Raised when the value of an unavailable output is read.

   type Note_Kind is (None, Near_Limit, Unavailable);

   type Note is record
      Kind : Note_Kind := None;
      Info : Text;
      --  Name of the input of a near_limit note, or the reason of an
      --  unavailable note.
   end record;

   function Image (N : Note) return String;
   --  "", "near_limit: e" or "unavailable: <reason>".

   type Output is private;
   --  One measured output: value, standard deviation and note.

   function Value (O : Output) return Real;
   function Std_Dev (O : Output) return Real;
   --  Both raise Unavailable_Error when the output is unavailable.
   function Note_Of (O : Output) return Note;
   function Is_Available (O : Output) return Boolean;
   function Image (O : Output) return String;

   type Gradient is array (1 .. Max_Inputs) of Real;

   type Propagated (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item  : Output;
            Grad  : Gradient := [others => 0.0];
            Count : Natural := 0;
         when False =>
            Err : Ricemath_Orbit.Error;
      end case;
   end record;
   --  Count is the number of inputs; Grad (1 .. Count) is the gradient, also
   --  of exact inputs. A failed call has no output with a correct deviation.

   type Correlation is array (1 .. Max_Inputs, 1 .. Max_Inputs) of Real;
   Identity : constant Correlation :=
     [for I in 1 .. Max_Inputs => [for J in 1 .. Max_Inputs =>
        (if I = J then 1.0 else 0.0)]];
   --  The matrix used when a call omits the correlation.

   type Range_Limit is record
      Lo, Hi         : Real := 0.0;
      Has_Lo, Has_Hi : Boolean := False;
   end record;
   --  Lo is a closed end, Hi an open end.

   type Text_Array is array (1 .. Max_Inputs) of Text;
   type Range_Array is array (1 .. Max_Inputs) of Range_Limit;

   type Input_Set is record
      Count   : Natural range 0 .. Max_Inputs := 0;
      Names   : Text_Array;
      Values  : Gradient := [others => 0.0];
      Std_Dev : Gradient := [others => 0.0];
      Ranges  : Range_Array;
      Corr    : Correlation := Identity;
   end record;

   function Variance_Std_Dev (S : Input_Set; G : Gradient) return Real;
   --  sqrt of the sum over i, j of g(i) g(j) u(i) u(j) r(i, j).

   function Check (S : Input_Set) return Propagated;
   --  Ok = False for a bad std_dev (named std_dev), a bad correlation or a
   --  nominal value outside its range. Otherwise Ok = True and Item holds the
   --  near_limit note, if any (value and deviation are zero).

   function Make
     (Plain : Real; G : Gradient; S : Input_Set; Warn : Note)
      return Propagated;
   --  The result for a smooth output: Plain, the deviation, the note.

   type Seam is record
      Name     : Text;
      Distance : Real := 0.0;
      Std_Dev  : Real := 0.0;
      Step     : Real := 0.0;
      Side     : Integer := -1;
   end record;
   type Seam_Array is array (Positive range <>) of Seam;
   type Side_Array is array (Positive range <>) of Integer;

   type Gradient_Function is access function
     (Sides : Side_Array) return Gradient;

   function Make_With_Seams
     (Plain : Real; Seams : Seam_Array; Grad_Of : not null Gradient_Function;
      S : Input_Set; Warn : Note) return Propagated;
   --  A seam is nearby when Distance <= 2 Std_Dev. All side combinations are
   --  compared; with step s <= 0.01 u the output has near_limit, deviation
   --  u + s and the winning gradient scaled by (u + s) / u. Otherwise the
   --  output is unavailable (reason "jump").

   function Unavailable_Output (Reason : String) return Output;

private

   type Output is record
      Val  : Real := 0.0;
      Dev  : Real := 0.0;
      Info : Note;
   end record;

end Ricemath_Orbit.Uncertain;
