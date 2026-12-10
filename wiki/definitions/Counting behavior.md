---
type: definition
kind: property
summary: A trained network shows counting behavior when a component of its state increases or decreases by a fixed amount per input symbol and is used to compare counts.
about: "[[Computational power of recurrent networks]]"
review: draft
---

A trained network shows **counting behavior** when a component of its state changes by a fixed amount each time a symbol is read, so that the component records how many symbols of a kind have been seen, and the network uses that record to decide its output. The count is carried across time steps rather than recomputed from the current input.

## Remarks

[[weiss2018practical]] identifies counting dimensions in the cell state of a trained LSTM on the two-block and three-block counting languages (Section 5, Figure 1). Counting behavior is the learned counterpart of the theoretical [[Unbounded counter memory]]: the architecture admits a counter, and the trained network uses one. A network can fit a finite sample of a counting task without counting, so evidence of counting behavior is evidence about the solution found, not only about the fit.
