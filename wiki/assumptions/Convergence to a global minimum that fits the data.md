---
type: assumption
aliases: [Convergence to an interpolating global minimum]
summary: What training converges to exists and is a global minimum of the training objective with zero training error.
axis: trajectory
implies: ["[[Interpolation of the training data]]"]
review: draft
---

Training converges, and its limit is a global minimum of the training objective that fits the training data exactly.

## Remarks

- The condition is about the run and not about the setup. A result under it says which of the many solutions that fit the data training reaches, and not whether it reaches one.
- In [[gunasekar2017implicit]] the condition is on the limit, as the scale of the initialization goes to zero, of what gradient flow converges to. The source expects it to hold in general when the factor has as many columns as rows (Section 3).
