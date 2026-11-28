# Common Rust errors

| Symptom | Investigation |
| --- | --- |
| Assignment to an immutable binding | Trace the binding from its declaration to the assignment. Decide which state changes over time. |
| Value used after move (`E0382`) | Identify the call or assignment that took ownership and compare with the last use of the value. |
| Overlapping exclusive and shared borrows (`E0502`) | Mark the origin and last use of each borrow. Look for mutation between those points. |
| Returned reference to local data (`E0515`) | Trace the returned reference back to the data owner and check when the owner goes out of scope. |
| Private item (`E0603`) | Draw the calling and defining modules and inspect the item's visibility. |
| Mismatched types (`E0308`) | Compare the expected type with the type of the expression, including intermediate values and all return paths. |
| Bounds or Unicode boundary panic | Check range endpoints and confirm whether the input is counted in elements, bytes, or characters. |
| Unwrap panic | Inspect the `Option` or `Result` before unwrapping and look at the caller's expected failure behavior. |
| Assertion difference | Copy the actual and expected values into the journal and trace the smallest case that separates them. |

The primary diagnostic generally identifies where the compiler or runtime
noticed a problem. The value may have become invalid earlier. Follow it back
through the code and use the [debugging guide](debugging-guide.md) for a
repeatable investigation.
