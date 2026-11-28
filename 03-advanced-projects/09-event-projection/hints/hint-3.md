# Technical guidance

A checkpoint describes an inclusive prefix, and position checks must happen independently per partition. A mutex prevents concurrent mutation but does not automatically roll back a partially applied batch. Consider how to validate a candidate state before making it visible.
