# Research: Record, pause and stop menu section

- R1 No dependency needed.
- R2 The real engines (epics Run and Capture) implement `RunControl` later; this keeps the GUI independent of them.
- R3 Closing the window while recording stops handsfree; stopping the recording first belongs to the Run engine.
