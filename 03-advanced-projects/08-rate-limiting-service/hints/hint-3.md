# Technical guidance

An eligibility observation can become stale while it is outside the critical section. Spend quota only after checking current state under the same lock. A window covers a half-open interval, so the tick exactly one duration from its start belongs to the next window.
