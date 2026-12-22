package body Ricemath_Orbit.Tle is
   function Tle_Checksum (Line : String) return Natural is
      Sum : Natural := 0;
   begin
      for C of Line loop
         if C in '0' .. '9' then
            Sum := (Sum + Character'Pos (C) - Character'Pos ('0')) mod 10;
         elsif C = '-' then
            Sum := (Sum + 1) mod 10;
         end if;
      end loop;
      return Sum;
   end Tle_Checksum;

   function Trim_End (S : String) return String is
      Last : Integer := S'Last;
   begin
      while Last >= S'First and then S (Last) in ASCII.CR | ASCII.LF loop
         Last := Last - 1;
      end loop;
      return S (S'First .. Last);
   end Trim_End;

   function Parse_Tle (Line1, Line2 : String) return Tle_Result is
      A : constant String (1 .. Trim_End (Line1)'Length) := Trim_End (Line1);
      B : constant String (1 .. Trim_End (Line2)'Length) := Trim_End (Line2);
      X : Element_Set;
      Bad_Field : exception;
      E : Error := Invalid_Input_Error ("line1",
        "must be 69 ASCII characters");
      procedure Fail (Name, Reason : String) is
      begin
         E := Invalid_Input_Error (Name, Reason);
         raise Bad_Field;
      end Fail;
      procedure Check_Line (Input : String; Number : Character; Name :
        String) is
         S : constant String (1 .. Input'Length) := Input;
      begin
         if S'Length /= 69 or else
           (for some C of S => Character'Pos (C) > 127)
         then
            Fail (Name, "must be 69 ASCII characters");
         end if;
         if S (1) /= Number or else S (2) /= ' ' then
            Fail (Name, "must start with its line number and a blank");
         end if;
         if S (69) not in '0' .. '9' or else
           Character'Pos (S (69)) - Character'Pos ('0') /= Tle_Checksum (S
        (1 .. 68))
         then
            Fail (Name & ".checksum",
        "does not match the digits of the line");
         end if;
      end Check_Line;
      procedure Blank (S : String; Pos : Positive; Name : String) is
      begin
         if S (Pos) /= ' ' then Fail (Name, "must be a blank"); end if;
      end Blank;
      function Digits_Value (S, Name : String) return Natural is
         V : Natural := 0;
         Seen : Boolean := False;
      begin
         for C of S loop
            if C in '0' .. '9' then
               V := V * 10 + Character'Pos (C) - Character'Pos ('0');
               Seen := True;
            elsif C /= ' ' or else Seen then
               Fail (Name, "must be decimal digits");
            end if;
         end loop;
         if not Seen then Fail (Name, "must not be empty"); end if;
         return V;
      end Digits_Value;
      function Trim_Decimal (S : String) return String is
         First : Integer := S'First;
         Last : Integer := S'Last;
         function Space (C : Character) return Boolean is
           (C = ' ' or else C in ASCII.HT .. ASCII.CR);
      begin
         while First <= Last and then Space (S (First)) loop
            First := First + 1;
         end loop;
         while Last >= First and then Space (S (Last)) loop
            Last := Last - 1;
         end loop;
         return S (First .. Last);
      end Trim_Decimal;
      function Decimal (S, Name : String) return Long_Float is
         T : constant String := Trim_Decimal (S);
         Start : Integer := T'First;
         Dot : Boolean := False;
      begin
         if T'Length > 0 and then T (Start) in '+' | '-' then
            Start := Start + 1;
         end if;
         for J in Start .. T'Last loop
            if T (J) = '.' and then not Dot then Dot := True;
            elsif T (J) not in '0' .. '9' then
               Fail (Name, "must be a decimal number");
            end if;
         end loop;
         return Long_Float'Value (T);
      exception
         when Constraint_Error =>
            Fail (Name, "must be a decimal number");
            return 0.0;
      end Decimal;
      function Implied (S : String; Name : String) return Long_Float is
         T : constant String (1 .. 8) := S;
         Sign : constant Character := (if T (1) = '-' then '-' else '+');
         Exp : constant Character := (if T (7) = '-' then '-' else '+');
      begin
         if T (1) not in ' ' | '+' | '-' or else T (7) not in ' ' | '+' | '-'
           or else T (8) not in '0' .. '9' or else
           (for some C of T (2 .. 6) => C not in '0' .. '9')
         then
            Fail (Name, "must be sign, 5 digits, exponent sign and digit");
         end if;
         return Long_Float'Value (Sign & "0." & T (2 .. 6) & "e" & Exp & T
        (8));
      end Implied;
      function Bounded (V, Lo, Hi : Long_Float; Open : Boolean; Name : String)
         return Long_Float is
      begin
         if not (V >= Lo and then (V < Hi or else (not Open and then V <=
        Hi)))
         then
            Fail (Name, "is outside its range");
         end if;
         return V;
      end Bounded;
   begin
      Check_Line (A, '1', "line1"); Check_Line (B, '2', "line2");
      X.Satnum := Digits_Value (A (3 .. 7), "satnum");
      X.Classification := A (8);
      if X.Classification not in 'a' .. 'z' | 'A' .. 'Z' then
         Fail ("classification", "must be a letter");
      end if;
      Blank (A, 9, "line1"); X.Designator := A (10 .. 17); Blank (A, 18,
        "line1");
      X.Epoch_Year := Digits_Value (A (19 .. 20), "epoch_year");
      X.Epoch_Year := X.Epoch_Year + (if X.Epoch_Year < 57 then 2000 else
        1900);
      X.Epoch_Day := Bounded (Decimal (A (21 .. 32), "epoch_day"), 1.0,
        367.0, True, "epoch_day");
      Blank (A, 33, "line1"); X.Ndot := Decimal (A (34 .. 43), "ndot");
      Blank (A, 44, "line1"); X.Nddot := Implied (A (45 .. 52), "nddot");
      Blank (A, 53, "line1"); X.Bstar := Implied (A (54 .. 61), "bstar");
      Blank (A, 62, "line1");
      if A (63) not in '0' .. '9' then
         Fail ("ephemeris_type", "must be a digit");
      end if;
      X.Ephemeris_Type := Character'Pos (A (63)) - Character'Pos ('0');
      Blank (A, 64, "line1"); X.Element_Number := Digits_Value (A (65 ..
        68), "element_number");
      if Digits_Value (B (3 .. 7), "line2.satnum") /= X.Satnum then
         Fail ("line2.satnum", "must equal the number of line 1");
      end if;
      Blank (B, 8, "line2");
      X.Inclination := Bounded (Decimal (B (9 .. 16), "inclination"), 0.0,
        180.0, False, "inclination");
      Blank (B, 17, "line2");
      X.Raan := Bounded (Decimal (B (18 .. 25), "raan"), 0.0, 360.0, True,
        "raan");
      Blank (B, 26, "line2");
      if (for some C of B (27 .. 33) => C not in '0' .. '9') then
         Fail ("eccentricity", "must be 7 digits");
      end if;
      X.Eccentricity := Decimal ("0." & B (27 .. 33), "eccentricity");
      Blank (B, 34, "line2");
      X.Arg_Perigee := Bounded (Decimal (B (35 .. 42), "arg_perigee"), 0.0,
        360.0, True, "arg_perigee");
      Blank (B, 43, "line2");
      X.Mean_Anomaly := Bounded (Decimal (B (44 .. 51), "mean_anomaly"),
        0.0, 360.0, True, "mean_anomaly");
      Blank (B, 52, "line2"); X.Mean_Motion := Decimal (B (53 .. 63),
        "mean_motion");
      if X.Mean_Motion <= 0.0 then
         Fail ("mean_motion", "must be greater than 0");
      end if;
      X.Rev_Number := Digits_Value (B (64 .. 68), "rev_number");
      return (True, X);
   exception
      when Bad_Field => return (False, E);
   end Parse_Tle;
end Ricemath_Orbit.Tle;
