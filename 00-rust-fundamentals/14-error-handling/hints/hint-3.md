# Technical guidance

The integer parser returns a Result. Unwrapping replaces a recoverable parse failure with a panic, and successful parsing still leaves the domain check for port zero.
