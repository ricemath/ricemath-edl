*> Shared paragraphs of the invalid-input program.
SETUP-SETTINGS.
    MOVE X"000000000000F87F" TO WS-NANR
    CALL "rm_edl_settings_default" USING BY REFERENCE WS-SET RM-DETAIL
        RETURNING WS-ST
    IF WS-ST NOT = RM-EDL-OK
        DISPLAY "settings default failed " WS-ST
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    .

*> Every value is 1.0; the first of each array is not a number. Lengths do not match.
INIT-VALUES.
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 16
        MOVE 1.0 TO ARGV(WS-I) WS-INP-V(WS-I) VALS(WS-I) ARR1(WS-I) ARR2(WS-I) ARR3(WS-I)
            ARR4(WS-I) ARR5(WS-I) ARR6(WS-I) ARRO(WS-I)
        MOVE 0.0 TO WS-INP-S(WS-I) SDS(WS-I)
    END-PERFORM
    MOVE WS-NAN TO ARGV(1) WS-INP-V(1) VALS(1) ARR1(1)
    MOVE WS-MARK TO WS-OUT1 WS-OUT2
    MOVE -7 TO WS-OUTI
    MOVE 0 TO RM-DETAIL-KIND RM-UNCERTAIN-VALUE
    MOVE "sutton_graves_mars" TO WS-KEY
    MOVE 18 TO WS-KEYLEN
    MOVE 2 TO WS-LEN
    MOVE 3 TO WS-OUTLEN
    MOVE 0 TO WS-BAD
    .

CHECK-INVALID.
    ADD 1 TO WS-COUNT
    IF WS-ST = RM-EDL-OK OR WS-ST NOT = RM-DETAIL-KIND
        OR WS-OUT1 NOT = WS-MARK OR WS-OUTI NOT = -7
        ADD 1 TO WS-FAILED
        DISPLAY "FAIL " FUNCTION TRIM(WS-NAME) " status " WS-ST
            " detail " RM-DETAIL-KIND
    END-IF
    .
