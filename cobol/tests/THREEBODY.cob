*> Replays tests/data/three_body.tsv (through cobol/tools/gen_cobol_three_body.py) against the C library:
*> the three-body and covariance functions. Each case: |got - oracle| <= 64 eps bound.
*> Given an input the library rejects, when it is called, then the status is invalid_input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. THREEBODY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO "target/cobol/three_body.dat"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-REC PIC X(400).
       WORKING-STORAGE SECTION.
       COPY RMORBIT-STATUS.
       COPY RMORBIT-STRUCTS.
       01 INBUF COMP-2 OCCURS 8 TIMES.
       01 OUTBUF COMP-2 OCCURS 36 TIMES.
       01 LG COMP-2 OCCURS 15 TIMES.
       01 COV COMP-2 OCCURS 36 TIMES.
       01 PV COMP-2 OCCURS 6 TIMES.
       01 DIAG COMP-2 OCCURS 6 TIMES.
       01 ST PIC S9(9) COMP-5.
       01 NAME-TXT PIC X(40).
       01 SEL-TXT PIC X(8).
       01 HEXTXT PIC X(16) OCCURS 10 TIMES.
       01 ONE-HEX PIC X(16).
       01 ONE-BYTES PIC X(8).
       01 ONE-VALUE REDEFINES ONE-BYTES COMP-2.
       01 EXPECT COMP-2.
       01 BOUND-V COMP-2.
       01 EPS COMP-2.
       01 DIFF COMP-2.
       01 TOL COMP-2.
       01 GOT COMP-2.
       01 SEL PIC S9(4).
       01 HI PIC 9(4).
       01 LO PIC 9(4).
       01 POS PIC 9(4).
       01 J PIC 9(4).
       01 BJ PIC 9(4).
       01 N PIC 9(4).
       01 IDX PIC 9(4).
       01 TOTAL PIC 9(6) VALUE 0.
       01 FAILED PIC 9(6) VALUE 0.
       01 EOF-FLAG PIC X VALUE "N".
       01 X1 COMP-2.
       01 X2 COMP-2.
       01 ZERO-V COMP-2 VALUE 0.0.
       01 ONE-V COMP-2 VALUE 1.0.
       01 NEG-V COMP-2 VALUE -1.0.
       01 TWO-V COMP-2 VALUE 2.0.
       01 BIG-M COMP-2 VALUE 0.75.
       PROCEDURE DIVISION.
       MAIN-PARA.
           COMPUTE EPS = 2.0 ** -52
           MOVE 0.0 TO COV(1)
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 36
              MOVE 0.0 TO COV(J)
           END-PERFORM
           MOVE 0.000001 TO DIAG(1)
           MOVE 0.000002 TO DIAG(2)
           MOVE 0.0000015 TO DIAG(3)
           MOVE 0.000000000001 TO DIAG(4)
           MOVE 0.000000000003 TO DIAG(5)
           MOVE 0.000000000002 TO DIAG(6)
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 6
              COMPUTE IDX = 7 * (J - 1) + 1
              MOVE DIAG(J) TO COV(IDX)
           END-PERFORM
           MOVE 0.0000000003 TO COV(4)
           MOVE 0.0000000003 TO COV(19)
           MOVE -0.0000000005 TO COV(11)
           MOVE -0.0000000005 TO COV(26)
           OPEN INPUT CASES
           PERFORM UNTIL EOF-FLAG = "Y"
              READ CASES
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END PERFORM RUN-CASE
              END-READ
           END-PERFORM
           CLOSE CASES
           PERFORM RUN-EXTRA
           DISPLAY "cases: " TOTAL " failed: " FAILED
           IF FAILED > 0 OR TOTAL < 500
              DISPLAY "COBOL THREEBODY FAILED"
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "COBOL THREEBODY PASSED"
           END-IF
           STOP RUN.
       RUN-CASE.
           UNSTRING CASE-REC DELIMITED BY SPACE INTO NAME-TXT SEL-TXT
              HEXTXT(1) HEXTXT(2) HEXTXT(3) HEXTXT(4) HEXTXT(5)
              HEXTXT(6) HEXTXT(7) HEXTXT(8) HEXTXT(9) HEXTXT(10)
           END-UNSTRING
           COMPUTE SEL = FUNCTION NUMVAL(SEL-TXT)
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 8
              MOVE HEXTXT(J) TO ONE-HEX
              PERFORM DECODE-HEX
              MOVE ONE-VALUE TO INBUF(J)
           END-PERFORM
           MOVE HEXTXT(9) TO ONE-HEX
           PERFORM DECODE-HEX
           MOVE ONE-VALUE TO EXPECT
           MOVE HEXTXT(10) TO ONE-HEX
           PERFORM DECODE-HEX
           MOVE ONE-VALUE TO BOUND-V
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           MOVE 0 TO ST
           MOVE 0.0 TO GOT
           PERFORM CALL-FUNCTION
           ADD 1 TO TOTAL
*> A negative zero from C breaks the decimal subtraction of the runtime: test equality first.
           IF GOT = EXPECT
              MOVE 0 TO DIFF
           ELSE
              COMPUTE DIFF = GOT - EXPECT
              IF DIFF < 0
                 COMPUTE DIFF = 0 - DIFF
              END-IF
           END-IF
           COMPUTE TOL = 64 * EPS * BOUND-V
           IF ST NOT = 0 OR DIFF > TOL
              ADD 1 TO FAILED
              IF FAILED < 100
                 DISPLAY "FAIL " FUNCTION TRIM(NAME-TXT) " " SEL-TXT
                    " status " ST " got " GOT " want " EXPECT
              END-IF
           END-IF.
       DECODE-HEX.
           PERFORM VARYING BJ FROM 1 BY 1 UNTIL BJ > 8
              COMPUTE POS = 2 * BJ - 1
              COMPUTE HI = FUNCTION ORD(ONE-HEX(POS:1)) - 1
              IF HI > 70
                 COMPUTE HI = HI - 87
              ELSE
                 COMPUTE HI = HI - 48
              END-IF
              COMPUTE LO = FUNCTION ORD(ONE-HEX(POS + 1:1)) - 1
              IF LO > 70
                 COMPUTE LO = LO - 87
              ELSE
                 COMPUTE LO = LO - 48
              END-IF
              COMPUTE N = HI * 16 + LO + 1
              MOVE FUNCTION CHAR(N) TO ONE-BYTES(BJ:1)
           END-PERFORM.
       CALL-FUNCTION.
           EVALUATE FUNCTION TRIM(NAME-TXT)
           WHEN "cr3bp_mass_ratio"
              CALL STATIC "rm_orbit_cr3bp_mass_ratio" USING BY VALUE INBUF(1) BY VALUE INBUF(2) BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
           WHEN "cr3bp_angular_rate"
              CALL STATIC "rm_orbit_cr3bp_angular_rate" USING BY VALUE INBUF(1) BY VALUE INBUF(2) BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
           WHEN "cr3bp_time_to_si"
              CALL STATIC "rm_orbit_cr3bp_time_to_si" USING BY VALUE INBUF(1) BY VALUE INBUF(2) BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
           WHEN "cr3bp_time_from_si"
              CALL STATIC "rm_orbit_cr3bp_time_from_si" USING BY VALUE INBUF(1) BY VALUE INBUF(2) BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
           WHEN "lagrange_points"
              CALL STATIC "rm_orbit_lagrange_points" USING BY VALUE INBUF(1) BY REFERENCE LG(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = 3 * (SEL - 1) + 1
              MOVE LG(IDX) TO GOT
           WHEN "cr3bp_to_si"
              CALL STATIC "rm_orbit_cr3bp_to_si" USING BY REFERENCE INBUF(1) BY VALUE INBUF(7) BY VALUE INBUF(8) BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = SEL + 1
              MOVE OUTBUF(IDX) TO GOT
           WHEN "cr3bp_from_si"
              CALL STATIC "rm_orbit_cr3bp_from_si" USING BY REFERENCE INBUF(1) BY VALUE INBUF(7) BY VALUE INBUF(8) BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = SEL + 1
              MOVE OUTBUF(IDX) TO GOT
           WHEN "state_transition_matrix"
              CALL STATIC "rm_orbit_state_transition_matrix" USING BY REFERENCE INBUF(1) BY VALUE INBUF(7) BY VALUE INBUF(8) BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = SEL + 1
              MOVE OUTBUF(IDX) TO GOT
           WHEN "propagate_covariance"
              CALL STATIC "rm_orbit_propagate_covariance" USING BY REFERENCE INBUF(1) BY REFERENCE COV(1) BY VALUE INBUF(7) BY VALUE INBUF(8) BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = SEL + 1
              MOVE OUTBUF(IDX) TO GOT
           WHEN "propagate_covariance_with_noise"
              CALL STATIC "rm_orbit_propagate_covariance_with_noise" USING BY REFERENCE INBUF(1) BY REFERENCE COV(1) BY REFERENCE COV(1) BY VALUE INBUF(7) BY VALUE INBUF(8) BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = SEL + 1
              MOVE OUTBUF(IDX) TO GOT
           WHEN "cr3bp_acceleration"
              CALL STATIC "rm_orbit_cr3bp_acceleration" USING BY REFERENCE INBUF(1) BY REFERENCE INBUF(4) BY VALUE INBUF(7) BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                   RETURNING ST
              COMPUTE IDX = SEL + 1
              MOVE OUTBUF(IDX) TO GOT
           WHEN "jacobi_constant"
              IF SEL < 0
                 CALL STATIC "rm_orbit_lagrange_points" USING BY VALUE INBUF(1) BY REFERENCE LG(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL
                      RETURNING ST
                 COMPUTE IDX = 3 * (0 - SEL - 1)
                 PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
                    COMPUTE N = IDX + J
                    MOVE LG(N) TO PV(J)
                    MOVE 0.0 TO PV(J + 3)
                 END-PERFORM
                 CALL STATIC "rm_orbit_jacobi_constant" USING BY REFERENCE PV(1) BY REFERENCE PV(4) BY VALUE INBUF(1) BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL
                      RETURNING ST
              ELSE
                 CALL STATIC "rm_orbit_jacobi_constant" USING BY REFERENCE INBUF(1) BY REFERENCE INBUF(4) BY VALUE INBUF(7) BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL
                      RETURNING ST
              END-IF
           WHEN OTHER
              DISPLAY "unknown function " NAME-TXT
              MOVE -1 TO ST
           END-EVALUATE.
       RUN-EXTRA.
*> Given one invalid input for each function, when it is called, then the status is invalid_input.
           CALL STATIC "rm_orbit_cr3bp_mass_ratio" USING BY VALUE ONE-V BY VALUE TWO-V BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_cr3bp_angular_rate" USING BY VALUE NEG-V BY VALUE ONE-V BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_cr3bp_time_to_si" USING BY VALUE ONE-V BY VALUE ZERO-V BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_cr3bp_time_from_si" USING BY VALUE ONE-V BY VALUE NEG-V BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_lagrange_points" USING BY VALUE BIG-M BY REFERENCE LG(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 6
              MOVE 0.0 TO PV(J)
           END-PERFORM
           MOVE 1.0 TO PV(1)
           MOVE 1.0 TO PV(5)
           CALL STATIC "rm_orbit_cr3bp_to_si" USING BY REFERENCE PV(1) BY VALUE ZERO-V BY VALUE ONE-V BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_cr3bp_from_si" USING BY REFERENCE PV(1) BY VALUE ONE-V BY VALUE ZERO-V BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_state_transition_matrix" USING BY REFERENCE PV(1) BY VALUE ONE-V BY VALUE NEG-V BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_propagate_covariance" USING BY REFERENCE PV(1) BY REFERENCE COV(1) BY VALUE ONE-V BY VALUE NEG-V BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_propagate_covariance_with_noise" USING BY REFERENCE PV(1) BY REFERENCE COV(1) BY REFERENCE COV(1) BY VALUE ONE-V BY VALUE NEG-V BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           MOVE 0.0 TO PV(1) PV(5)
           CALL STATIC "rm_orbit_cr3bp_acceleration" USING BY REFERENCE PV(1) BY REFERENCE PV(4) BY VALUE TWO-V BY REFERENCE OUTBUF(1) BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID
           CALL STATIC "rm_orbit_jacobi_constant" USING BY REFERENCE PV(1) BY REFERENCE PV(4) BY VALUE TWO-V BY REFERENCE GOT BY REFERENCE RM-ORBIT-ERROR-DETAIL RETURNING ST
           PERFORM EXPECT-INVALID.
       EXPECT-INVALID.
           ADD 1 TO TOTAL
           IF FUNCTION MOD(ST, 256) NOT = RM-ORBIT-INVALID-INPUT
              DISPLAY "extra: status " ST " is not invalid_input"
              ADD 1 TO FAILED
           END-IF.
