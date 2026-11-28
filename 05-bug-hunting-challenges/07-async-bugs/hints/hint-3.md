# Technical guidance

Dropping an async future drops its locals even when the receiver survives. An in-progress frame needs a longer-lived state, and EOF must account for whether a frame is open.
