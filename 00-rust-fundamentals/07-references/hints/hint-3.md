# Technical guidance

The signature promises a view tied to the input. An owned temporary buffer has a shorter lifetime. Text slicing and trimming can produce borrowed views of the caller's string.
