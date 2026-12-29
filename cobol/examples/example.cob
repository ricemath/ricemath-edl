>>SOURCE FORMAT FREE
*> Canopy diameter: a plain call, a call with an uncertainty, and an error.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMEDL-ARGS.
01 DRAG-AREA COMP-2 VALUE 10.0.
01 DRAG-COEFFICIENT COMP-2 VALUE 1.5.
01 DIAMETER COMP-2.
01 SHOW PIC -9(4).9(6).
01 SHOW-CODE PIC 9(3).
PROCEDURE DIVISION.
MAIN-PARA.
    CALL "rm_edl_parachute_canopy_diameter" USING BY VALUE DRAG-AREA
        BY VALUE DRAG-COEFFICIENT BY REFERENCE DIAMETER RM-DETAIL
        RETURNING WS-ST
    MOVE DIAMETER TO SHOW
    DISPLAY "diameter (m): " SHOW
    *> The same call with a standard deviation: 10.0 m2 plus or minus 0.5 m2.
    MOVE 10.0 TO WS-INP-V(1)
    MOVE 0.5 TO WS-INP-S(1)
    MOVE 1.5 TO WS-INP-V(2)
    MOVE 0.0 TO WS-INP-S(2)
    CALL "rm_edl_parachute_canopy_diameter_u" USING BY REFERENCE WS-INP
        BY REFERENCE RM-UNCERTAIN RM-DETAIL RETURNING WS-ST
    MOVE RM-UNCERTAIN-VALUE TO SHOW
    DISPLAY "diameter (m): " SHOW
    MOVE RM-UNCERTAIN-STD-DEV TO SHOW
    DISPLAY "standard deviation (m): " SHOW
    *> A drag area below 0 is an error: the status is not 0 and the result is not changed.
    MOVE -1.0 TO DRAG-AREA
    CALL "rm_edl_parachute_canopy_diameter" USING BY VALUE DRAG-AREA
        BY VALUE DRAG-COEFFICIENT BY REFERENCE DIAMETER RM-DETAIL
        RETURNING WS-ST
    MOVE WS-ST TO SHOW-CODE
    DISPLAY "status: " SHOW-CODE
    STOP RUN.
