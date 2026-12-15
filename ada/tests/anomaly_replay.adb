with Replay;

package body Anomaly_Replay is

   package R is new Replay (Real);

   function Pick (Which : Positive; X, E : Real) return A.Result is
     (case Which is
         when 1 => A.True_From_Eccentric (X, E),
         when 2 => A.Eccentric_From_True (X, E),
         when 3 => A.Mean_From_Eccentric (X, E),
         when 4 => A.True_From_Hyperbolic (X, E),
         when 5 => A.Hyperbolic_From_True (X, E),
         when others => A.Mean_From_Hyperbolic (X, E));

   function Conv
     (Which : Positive; Args : R.Real_Vectors.Vector) return R.Outcome
   is
      Z : constant A.Result := Pick (Which, Args.Element (1), Args.Element (2));
   begin
      if Z.Ok then
         return (Ok => True, Value => Z.Value);
      end if;
      return (Ok => False, Err => Z.Err);
   end Conv;

   function F1 (O, F : String; Args : R.Real_Vectors.Vector) return R.Outcome is
     (Conv (1, Args));
   function F2 (O, F : String; Args : R.Real_Vectors.Vector) return R.Outcome is
     (Conv (2, Args));
   function F3 (O, F : String; Args : R.Real_Vectors.Vector) return R.Outcome is
     (Conv (3, Args));
   function F4 (O, F : String; Args : R.Real_Vectors.Vector) return R.Outcome is
     (Conv (4, Args));
   function F5 (O, F : String; Args : R.Real_Vectors.Vector) return R.Outcome is
     (Conv (5, Args));
   function F6 (O, F : String; Args : R.Real_Vectors.Vector) return R.Outcome is
     (Conv (6, Args));

   function Run_All (File : String) return Natural is
      Total : Natural := 0;
      procedure Go (Name : String; F : R.Call_Function) is
      begin
         Total := Total + R.Run (File, Name, F).Failures;
      end Go;
   begin
      Go ("true_from_eccentric", F1'Access);
      Go ("eccentric_from_true", F2'Access);
      Go ("mean_from_eccentric", F3'Access);
      Go ("true_from_hyperbolic", F4'Access);
      Go ("hyperbolic_from_true", F5'Access);
      Go ("mean_from_hyperbolic", F6'Access);
      return Total;
   end Run_All;

end Anomaly_Replay;
