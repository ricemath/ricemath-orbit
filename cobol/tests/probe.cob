       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X COMP-2 VALUE 0.3.
       01 E COMP-2 VALUE 0.5.
       01 OUT COMP-2.
       01 ST PIC S9(9) COMP-5.
       01 DET PIC X(256).
       PROCEDURE DIVISION.
           CALL "rm_orbit_true_from_eccentric" USING BY VALUE X E
               BY REFERENCE OUT DET RETURNING ST
           DISPLAY ST " " OUT
           STOP RUN.
