# Technical guidance

Subtraction is order-dependent. The checked integer division API uses the same absence signal for zero and overflow, so the caller has to preserve that distinction.
