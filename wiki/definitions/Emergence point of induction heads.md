---
type: definition
kind: quantity
summary: "The number of training steps at the first knot of a piecewise linear curve with three segments, fitted to the prefix-matching score of a language model during training."
source: "[[aoyama2026predicting]]"
locator: "Section 5.2 and Appendix C.1"
uses: ["[[Prefix-matching score of an attention head]]", "[[Induction head]]"]
review: draft
---

Follow the [[Prefix-matching score of an attention head|prefix-matching score]] of a language model over training, and fit to it a continuous piecewise linear curve with three segments: a flat start, a rise and a plateau. The **emergence point** of [[Induction heads|induction heads]] is the training step at the first knot, where the rise begins. It can be counted in updates or in training tokens.

```quote
We choose three as we observe the initial stagnation phase, where the score is around 0, the abrupt improvement phase, and the eventual plateau phase. We then take the “knot” between the first two segments and operationalize that point as the emergence point.
```

## Remarks

- The definition fixes the time of the change without a threshold on the score. The slope of the second segment is a second quantity, how fast the score rises once it does.
- It is read off a finished run, so on its own it does not predict anything.
- Its resolution is that of the checkpoints. The source saves 30 for each model, more densely early in training.
- A definition through the weights of a minimal model: [[Formation time of a three-parameter induction head]].
