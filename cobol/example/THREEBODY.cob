*> The Earth and the Moon: mass ratio, Lagrange points, Jacobi constant at L1, then one input that is not allowed.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. THREEBODY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMORBIT-STATUS.
       COPY RMORBIT-STRUCTS.
       01 M1 COMP-2 VALUE 5.972E24.
       01 M2 COMP-2 VALUE 7.342E22.
       01 BAD-M2 COMP-2 VALUE 6.0E24.
       01 MU-RATIO COMP-2.
       01 STILL COMP-2 OCCURS 3 TIMES VALUE 0.0.
       01 JACOBI COMP-2.
       01 ST PIC S9(9) COMP-5.
       01 KIND PIC 9(4).
       01 SHOWN PIC -(6)9.999999.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           CALL STATIC "rm_orbit_cr3bp_mass_ratio" USING BY VALUE M1 M2
              BY REFERENCE MU-RATIO RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM CHECK-STATUS
           MOVE MU-RATIO TO SHOWN
           DISPLAY "mass ratio:     " SHOWN
           CALL STATIC "rm_orbit_lagrange_points" USING BY VALUE MU-RATIO
              BY REFERENCE RM-ORBIT-LAGRANGE RM-ORBIT-ERROR-DETAIL
              RETURNING ST
           PERFORM CHECK-STATUS
           MOVE RM-ORBIT-LAGRANGE-L1(1) TO SHOWN
           DISPLAY "L1 x:           " SHOWN
           CALL STATIC "rm_orbit_jacobi_constant" USING
              BY REFERENCE RM-ORBIT-LAGRANGE-L1(1) STILL(1)
              BY VALUE MU-RATIO
              BY REFERENCE JACOBI RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM CHECK-STATUS
           MOVE JACOBI TO SHOWN
           DISPLAY "Jacobi at L1:   " SHOWN
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           CALL STATIC "rm_orbit_cr3bp_mass_ratio" USING BY VALUE M1
              BAD-M2 BY REFERENCE MU-RATIO RM-ORBIT-ERROR-DETAIL
              RETURNING ST
           COMPUTE KIND = FUNCTION MOD(ST, 256)
           DISPLAY "bad mass: kind " KIND " field "
              RM-ORBIT-ERROR-DETAIL-FIELD(1:2)
           STOP RUN.
       CHECK-STATUS.
           IF ST NOT = 0
              DISPLAY "unexpected status " ST
              MOVE 1 TO RETURN-CODE
              STOP RUN
           END-IF.
