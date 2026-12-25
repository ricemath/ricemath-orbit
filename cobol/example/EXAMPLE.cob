*> One transfer between two circular orbits, then one call with an input that is not allowed.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMORBIT-STATUS.
       COPY RMORBIT-STRUCTS.
       01 R1 COMP-2 VALUE 7000.0.
       01 R2 COMP-2 VALUE 42164.0.
       01 MU COMP-2 VALUE 398600.4418.
       01 BAD-R1 COMP-2 VALUE -7000.0.
       01 HOH-OUT.
          05 HOH-DV1 COMP-2.
          05 HOH-DV2 COMP-2.
          05 HOH-TOF COMP-2.
       01 ST PIC S9(9) COMP-5.
       01 KIND PIC 9(4).
       01 SHOWN PIC -(6)9.999999.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           CALL STATIC "rm_orbit_hohmann" USING BY VALUE R1 R2 MU
              BY REFERENCE HOH-OUT RM-ORBIT-ERROR-DETAIL RETURNING ST
           IF ST NOT = 0
              DISPLAY "unexpected status " ST
              MOVE 1 TO RETURN-CODE
              STOP RUN
           END-IF
           MOVE HOH-DV1 TO SHOWN
           DISPLAY "first burn (km/s):  " SHOWN
           MOVE HOH-DV2 TO SHOWN
           DISPLAY "second burn (km/s): " SHOWN
           MOVE HOH-TOF TO SHOWN
           DISPLAY "flight time (s):    " SHOWN
           MOVE LOW-VALUES TO RM-ORBIT-ERROR-DETAIL
           CALL STATIC "rm_orbit_hohmann" USING BY VALUE BAD-R1 R2 MU
              BY REFERENCE HOH-OUT RM-ORBIT-ERROR-DETAIL RETURNING ST
           COMPUTE KIND = FUNCTION MOD(ST, 256)
           DISPLAY "bad radius: kind " KIND " field "
              RM-ORBIT-ERROR-DETAIL-FIELD(1:2)
           STOP RUN.
