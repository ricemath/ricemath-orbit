       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TAB COMP-2 OCCURS 4 TIMES.
       01 OUT COMP-2 OCCURS 4 TIMES.
       01 FX COMP-1 VALUE 0.3.
       01 FE COMP-1 VALUE 0.5.
       01 FO COMP-1.
       01 ST PIC S9(9) COMP-5.
       01 DET PIC X(256).
       PROCEDURE DIVISION.
           MOVE 0.3 TO TAB(1)
           MOVE 0.5 TO TAB(2)
           CALL STATIC "rm_orbit_true_from_eccentric" USING BY VALUE
               TAB(1) TAB(2)
               BY REFERENCE OUT(1) DET RETURNING ST
           DISPLAY ST " " OUT(1)
           CALL STATIC "rm_orbit_true_from_eccentric_f32" USING BY VALUE
               FX FE
               BY REFERENCE FO DET RETURNING ST
           DISPLAY ST " " FO
           STOP RUN.
