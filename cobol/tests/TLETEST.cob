*> Replays tests/data/tle.tsv (through cobol/tools/gen_cobol_tle.py) against parse_tle and
*> tle_checksum, then runs sgp4_init on a parsed element set and on a bad gravity code.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TLETEST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO "target/cobol/tle.dat"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-REC PIC X(600).
       WORKING-STORAGE SECTION.
       COPY RMORBIT-STATUS.
       COPY RMORBIT-STRUCTS.
       01 LINE1 PIC X(80).
       01 LINE2 PIC X(80).
       01 LEN1 PIC 9(18) COMP-5.
       01 LEN2 PIC 9(18) COMP-5.
       01 CSUM PIC X.
       01 CSUM-N PIC 9(4).
       01 ST PIC S9(9) COMP-5.
       01 GRAV PIC S9(9) COMP-5.
       01 ONE-HEX PIC X(16).
       01 ONE-BYTES PIC X(8).
       01 ONE-VALUE REDEFINES ONE-BYTES COMP-2.
       01 WANT COMP-2 OCCURS 14 TIMES.
       01 GOT COMP-2 OCCURS 14 TIMES.
       01 EPS COMP-2.
       01 DIFF COMP-2.
       01 TOL COMP-2.
       01 HI PIC 9(4).
       01 LO PIC 9(4).
       01 POS PIC 9(4).
       01 BJ PIC 9(4).
       01 J PIC 9(4).
       01 N PIC 9(4).
       01 TOTAL PIC 9(6) VALUE 0.
       01 FAILED PIC 9(6) VALUE 0.
       01 EOF-FLAG PIC X VALUE "N".
       01 SAVED PIC X VALUE "N".
       01 SAVED-TLE PIC X(120).
       01 SGP4-OUT.
          05 SGP4-WORDS PIC 9(18) COMP-5 OCCURS 64 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARA.
           COMPUTE EPS = 2.0 ** -52
           OPEN INPUT CASES
           PERFORM UNTIL EOF-FLAG = "Y"
              READ CASES
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END PERFORM RUN-CASE
              END-READ
           END-PERFORM
           CLOSE CASES
           PERFORM RUN-SGP4
           DISPLAY "cases: " TOTAL " failed: " FAILED
           IF FAILED > 0 OR TOTAL = 0
              DISPLAY "COBOL TLE TEST FAILED"
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "COBOL TLE TEST PASSED"
           END-IF
           STOP RUN.
       RUN-CASE.
           MOVE CASE-REC(8:80) TO LINE1
           MOVE CASE-REC(88:80) TO LINE2
           COMPUTE LEN1 = FUNCTION NUMVAL(CASE-REC(2:3))
           COMPUTE LEN2 = FUNCTION NUMVAL(CASE-REC(5:3))
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 14
              COMPUTE POS = 169 + (J - 1) * 16
              MOVE CASE-REC(POS:16) TO ONE-HEX
              PERFORM DECODE-HEX
              MOVE ONE-VALUE TO WANT(J)
           END-PERFORM
           ADD 1 TO TOTAL
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           IF CASE-REC(1:1) = "P"
              PERFORM CHECK-PARSE
           ELSE
              PERFORM CHECK-CHECKSUM
           END-IF.
       CHECK-CHECKSUM.
*> Given a line, when tle_checksum runs, then the digit equals the reference digit.
           MOVE LOW-VALUES TO CSUM
           CALL STATIC "rm_orbit_tle_checksum" USING BY REFERENCE LINE1
              BY VALUE LEN1 BY REFERENCE CSUM RM-ORBIT-ERROR-DETAIL
              RETURNING ST
           COMPUTE CSUM-N = FUNCTION ORD(CSUM) - 1
           IF ST NOT = 0 OR CSUM-N NOT = WANT(1)
              ADD 1 TO FAILED
              DISPLAY "FAIL checksum status " ST " got " CSUM-N
                 " want " WANT(1)
           END-IF.
       CHECK-PARSE.
           CALL STATIC "rm_orbit_parse_tle" USING BY REFERENCE LINE1
              BY VALUE LEN1 BY REFERENCE LINE2 BY VALUE LEN2
              BY REFERENCE RM-ORBIT-TLE RM-ORBIT-ERROR-DETAIL
              RETURNING ST
           IF CASE-REC(168:1) = "E"
*> Given bad lines, when parse_tle runs, then the status is an error and the program goes on.
              IF FUNCTION MOD(ST, 256) = 0
                 ADD 1 TO FAILED
                 DISPLAY "FAIL parse_tle accepted a bad line: "
                    FUNCTION TRIM(LINE1)
              END-IF
           ELSE
              PERFORM COMPARE-TLE
              IF SAVED = "N"
                 MOVE 0 TO GRAV
                 CALL STATIC "rm_orbit_sgp4_init" USING BY REFERENCE
                    RM-ORBIT-TLE BY VALUE GRAV BY REFERENCE SGP4-OUT
                    RM-ORBIT-ERROR-DETAIL RETURNING ST
                 IF ST = 0
                    MOVE RM-ORBIT-TLE TO SAVED-TLE
                    MOVE "Y" TO SAVED
                 END-IF
              END-IF
           END-IF.
       COMPARE-TLE.
           MOVE RM-ORBIT-TLE-SATNUM TO GOT(1)
           MOVE RM-ORBIT-TLE-EPOCH-YEAR TO GOT(2)
           MOVE RM-ORBIT-TLE-EPOCH-DAY TO GOT(3)
           MOVE RM-ORBIT-TLE-NDOT TO GOT(4)
           MOVE RM-ORBIT-TLE-NDDOT TO GOT(5)
           MOVE RM-ORBIT-TLE-BSTAR TO GOT(6)
           MOVE RM-ORBIT-TLE-ECCENTRICITY TO GOT(7)
           MOVE RM-ORBIT-TLE-INCLINATION TO GOT(8)
           MOVE RM-ORBIT-TLE-RAAN TO GOT(9)
           MOVE RM-ORBIT-TLE-ARG-PERIGEE TO GOT(10)
           MOVE RM-ORBIT-TLE-MEAN-ANOMALY TO GOT(11)
           MOVE RM-ORBIT-TLE-MEAN-MOTION TO GOT(12)
           MOVE RM-ORBIT-TLE-REV-NUMBER TO GOT(13)
           MOVE RM-ORBIT-TLE-ELEMENT-NUMBER TO GOT(14)
           IF ST NOT = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL parse_tle status " ST " " FUNCTION TRIM(LINE1)
           ELSE
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > 14
                 COMPUTE DIFF = FUNCTION ABS(GOT(J) - WANT(J))
                 COMPUTE TOL = 64 * EPS * (FUNCTION ABS(WANT(J)) + 1)
                 IF DIFF > TOL
                    ADD 1 TO FAILED
                    DISPLAY "FAIL parse_tle field " J " got " GOT(J)
                       " want " WANT(J)
                 END-IF
              END-PERFORM
           END-IF.
       RUN-SGP4.
*> Given a parsed element set, when sgp4_init runs with each gravity set, then it succeeds.
           ADD 1 TO TOTAL
           IF SAVED = "N"
              ADD 1 TO FAILED
              DISPLAY "FAIL no parsed element set was accepted by sgp4_init"
           END-IF
           MOVE SAVED-TLE TO RM-ORBIT-TLE
           PERFORM VARYING GRAV FROM 0 BY 1 UNTIL GRAV > 1
              ADD 1 TO TOTAL
              CALL STATIC "rm_orbit_sgp4_init" USING BY REFERENCE
                 RM-ORBIT-TLE BY VALUE GRAV BY REFERENCE SGP4-OUT
                 RM-ORBIT-ERROR-DETAIL RETURNING ST
              IF ST NOT = 0
                 ADD 1 TO FAILED
                 DISPLAY "FAIL sgp4_init gravity " GRAV " status " ST
              END-IF
           END-PERFORM
*> Given an unknown gravity code, when sgp4_init runs, then the status is invalid_input.
           ADD 1 TO TOTAL
           MOVE 99 TO GRAV
           CALL STATIC "rm_orbit_sgp4_init" USING BY REFERENCE
              RM-ORBIT-TLE BY VALUE GRAV BY REFERENCE SGP4-OUT
              RM-ORBIT-ERROR-DETAIL RETURNING ST
           IF FUNCTION MOD(ST, 256) NOT = RM-ORBIT-INVALID-INPUT
              ADD 1 TO FAILED
              DISPLAY "FAIL sgp4_init bad gravity status " ST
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
