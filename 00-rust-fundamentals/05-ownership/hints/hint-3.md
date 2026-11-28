# Technical guidance

A by-value String parameter takes ownership. Formatting only reads the original characters, so consider which function needs ownership and which can read a borrowed view.
