---
type: definition
kind: object
summary: RASP-L is a restricted version of the RASP language, whose programs compile into transformer weights and whose operations are elementwise maps and causal attention.
source: "[[zhou2023what]]"
locator: "Section 3.2"
review: draft
---

A **RASP-L program** is a program in a restricted version of RASP, the language designed for the computational model of a transformer: a straight-line sequence of elementwise operations on sequences and of causal attention operations, each of which compiles into at most one transformer layer. In RASP-L all variables are bounded integers, token indices may only be compared in order or moved to the predecessor or the successor, and an aggregation may take the minimum or the maximum as well as the mean. A program of this kind accepts an input sequence of any length and returns an output sequence of the same length, so one program defines the next-token function at every length.

```quote
To address these concerns, we define a variant of RASP which we call RASP-L, which is a restricted subset of RASP along with one additional feature. [...] the primary restrictions are: all variables are bounded integers (int8) to avoid arbitrary-precision and numerical stability issues, and token indices are treated specially. [...] Finally, RASP-L has one added feature: it allows “min” and “max” aggregations in the aggr function, in addition to the standard “mean” aggregation of RASP.
```

## Remarks

- The paper calls RASP-L a subset of RASP "intended to be easy-to-learn and uniform", where uniform means that one set of weights works at every input length. Its restrictions are meant to exclude programs that a transformer can represent in principle but not learn from short inputs.
- The source's full definition, with its type system for indices, is in Appendix E; the passage above is the summary in Section 3.2.
- The definition is an object rather than a condition: a task either has a short RASP-L program or it does not, and that is a property of the task, not a part of the setup that a result holds under.
