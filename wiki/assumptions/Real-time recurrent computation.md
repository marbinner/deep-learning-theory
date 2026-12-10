---
type: assumption
summary: The network reads one input symbol per recurrent step and answers after the last symbol, with no further steps once the input is consumed.
axis: algorithm
source: "[[merrill2019sequential]]"
locator: "Section 2, constraint 1"
review: draft
---

The network performs one iteration of computation per input symbol, and the answer is read from its state after the last symbol. It takes no recurrent steps after the input has been consumed. This is the *real-time* restriction on the computation.

```quote
Real-time: The network performs one iteration of computation per input symbol.
```

## Remarks

The source contrasts this with the classical construction of Siegelmann and Sontag, in which an RNN may perform an unbounded number of recurrent steps after the input has been consumed (Section 2). The restriction is on the computation, not on how the parameters are found; a statement under it says nothing about training.
