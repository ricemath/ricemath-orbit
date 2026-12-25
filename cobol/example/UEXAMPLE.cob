*> Plain calls first, then the same calls with measured inputs (-U entries of RMORBIT-U-CALLS).
*> Build: see cobol/README.md. Prints "COBOL UEXAMPLE PASSED" when every check holds.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UEXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMORBIT-STATUS.
       COPY RMORBIT-STRUCTS.
       COPY RMORBIT-U-DATA.
       01 ANOMALY COMP-2 VALUE 0.5.
       01 ECC COMP-2 VALUE 0.3.
       01 PLAIN-OUT COMP-2.
       01 PLAIN-ST PIC S9(9) COMP-5.
       01 SD1 COMP-2 VALUE 0.01.
       01 SD2 COMP-2 VALUE 0.02.
       01 RHO COMP-2 VALUE 0.5.
       01 VAR COMP-2.
       01 DIFF COMP-2.
       01 T1 COMP-2.
       01 T2 COMP-2.
       01 TOL COMP-2.
       01 BITS PIC X(8).
       01 BAD-SD REDEFINES BITS COMP-2.
       01 FAILED PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARA.
*> Plain usage: the plain call has the plain signature and result.
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           CALL STATIC "rm_orbit_true_from_eccentric" USING BY VALUE
              ANOMALY ECC BY REFERENCE PLAIN-OUT RM-ORBIT-ERROR-DETAIL
              RETURNING PLAIN-ST
           IF PLAIN-ST NOT = 0
              DISPLAY "plain call failed"
              ADD 1 TO FAILED
           END-IF
           PERFORM CHECK-NOMINAL
           PERFORM CHECK-COVARIANCE
           PERFORM CHECK-EXACT
           PERFORM CHECK-BAD-DEVIATIONS
           PERFORM CHECK-NOMINAL-ERROR
           PERFORM CHECK-RANGE-WARNING
           PERFORM CHECK-JUMP
           IF FAILED > 0
              DISPLAY "COBOL UEXAMPLE FAILED"
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "COBOL UEXAMPLE PASSED"
           END-IF
           STOP RUN.
       SET-INPUTS.
           MOVE ANOMALY TO U-VALUE(1)
           MOVE ECC TO U-VALUE(2)
           MOVE SD1 TO U-STD-DEV(1)
           MOVE SD2 TO U-STD-DEV(2)
           MOVE 0 TO U-USE-CORR
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL.
       CHECK-NOMINAL.
*> Given the measured call, when it runs, then the nominal value equals the plain value.
           PERFORM SET-INPUTS
           PERFORM TRUE-FROM-ECCENTRIC-U
           IF U-STATUS NOT = 0 OR U-OUT-VALUE(1) NOT = PLAIN-OUT
              DISPLAY "nominal differs from plain"
              ADD 1 TO FAILED
           END-IF
           MOVE U-OUT-NOTE(1) TO U-NOTE-ARG
           PERFORM RM-NOTE-TEXT-U
           IF U-NOTE-TEXT NOT = "none"
              DISPLAY "note text of a clean call: " U-NOTE-TEXT
              ADD 1 TO FAILED
           END-IF
           COMPUTE T1 = U-OUT-GRAD(1) * SD1
           COMPUTE T2 = U-OUT-GRAD(2) * SD2
           COMPUTE VAR = T1 * T1 + T2 * T2
           PERFORM CHECK-VARIANCE.
       CHECK-VARIANCE.
           COMPUTE T1 = U-OUT-STD-DEV(1) * U-OUT-STD-DEV(1)
           COMPUTE DIFF = FUNCTION ABS(T1 - VAR)
           COMPUTE TOL = 0.000000001 * VAR
           IF DIFF > TOL
              DISPLAY "variance differs from the gradient formula " U-OUT-STD-DEV(1) " " VAR
              ADD 1 TO FAILED
           END-IF.
       CHECK-COVARIANCE.
*> Given a correlation of 0.5, when it runs, then the cross term is added.
           PERFORM SET-INPUTS
           MOVE 1 TO U-CORR(1) U-CORR(4)
           MOVE RHO TO U-CORR(2) U-CORR(3)
           MOVE 1 TO U-USE-CORR
           PERFORM TRUE-FROM-ECCENTRIC-U
           COMPUTE T1 = U-OUT-GRAD(1) * SD1
           COMPUTE T2 = U-OUT-GRAD(2) * SD2
           COMPUTE VAR = T1 * T1 + T2 * T2 + 2 * RHO * T1 * T2
           PERFORM CHECK-VARIANCE.
       CHECK-EXACT.
*> Given all inputs exact, when it runs, then the deviation is zero.
           PERFORM SET-INPUTS
           MOVE 0 TO U-STD-DEV(1) U-STD-DEV(2)
           PERFORM TRUE-FROM-ECCENTRIC-U
           IF U-STATUS NOT = 0 OR U-OUT-STD-DEV(1) NOT = 0
              DISPLAY "exact inputs gave a deviation"
              ADD 1 TO FAILED
           END-IF.
       CHECK-BAD-DEVIATIONS.
*> Given a negative, infinite or NaN deviation, when it runs, then the detail names std_dev.
           PERFORM SET-INPUTS
           MOVE -0.01 TO U-STD-DEV(1)
           PERFORM CHECK-STD-DEV-ERROR
           PERFORM SET-INPUTS
           MOVE X"000000000000F07F" TO BITS
           MOVE BAD-SD TO U-STD-DEV(2)
           PERFORM CHECK-STD-DEV-ERROR
           PERFORM SET-INPUTS
           MOVE X"000000000000F87F" TO BITS
           MOVE BAD-SD TO U-STD-DEV(1)
           PERFORM CHECK-STD-DEV-ERROR.
       CHECK-STD-DEV-ERROR.
           PERFORM TRUE-FROM-ECCENTRIC-U
           IF U-STATUS = 0 OR RM-ORBIT-ERROR-DETAIL-FIELD(1:7)
              NOT = "std_dev"
              DISPLAY "bad deviation is not named std_dev"
              ADD 1 TO FAILED
           END-IF.
       CHECK-NOMINAL-ERROR.
*> Given an invalid nominal value, when it runs, then the plain status and field come back.
           PERFORM SET-INPUTS
           MOVE 1.5 TO U-VALUE(2)
           PERFORM TRUE-FROM-ECCENTRIC-U
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           CALL STATIC "rm_orbit_true_from_eccentric" USING BY VALUE
              ANOMALY U-VALUE(2) BY REFERENCE PLAIN-OUT
              RM-ORBIT-ERROR-DETAIL RETURNING PLAIN-ST
           IF U-STATUS = 0 OR U-STATUS NOT = PLAIN-ST
              DISPLAY "nominal error differs from plain"
              ADD 1 TO FAILED
           END-IF.
       CHECK-RANGE-WARNING.
*> Given e near its limit, when it runs, then the result is complete and note is near_limit.
           PERFORM SET-INPUTS
           MOVE 0.995 TO U-VALUE(2)
           PERFORM TRUE-FROM-ECCENTRIC-U
           MOVE U-OUT-NOTE(1) TO U-NOTE-ARG
           PERFORM RM-NOTE-TEXT-U
           IF U-STATUS NOT = 0 OR U-NOTE-KIND NOT = U-NOTE-NEAR-LIMIT
              OR U-NOTE-POSITION NOT = 2
              OR U-NOTE-TEXT NOT = "near_limit"
              DISPLAY "range warning: " U-STATUS " " U-NOTE-TEXT
              ADD 1 TO FAILED
           END-IF.
       CHECK-JUMP.
*> Given a jump with no available output, when it runs, then the call is an error.
           MOVE 1 TO U-VALUE(1)
           MOVE 0 TO U-VALUE(2) U-VALUE(3)
           COMPUTE U-VALUE(4) = 6.283185307179586 - 0.001
           MOVE 1 TO U-VALUE(5)
           MOVE 0 TO U-STD-DEV(1) U-STD-DEV(2) U-STD-DEV(3)
              U-STD-DEV(5)
           MOVE 0.01 TO U-STD-DEV(4)
           MOVE 0 TO U-USE-CORR
           PERFORM TIME-OF-FLIGHT-U
           IF U-STATUS = 0
              DISPLAY "jump with no available output returned success"
              ADD 1 TO FAILED
           END-IF.
       COPY RMORBIT-U-CALLS.
