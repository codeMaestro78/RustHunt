# Technical guidance

A reference into a Vec cannot survive a mutation that may reallocate it. Arrange the work so the snapshot owns its text before the exclusive borrow begins.
