---
type: definition
kind: object
axis: [data, target]
summary: A task on four objects in which the label is true when the first pair is equal exactly if the second pair is equal.
source: "[[geiger2024finding]]"
locator: "Section 4"
review: draft
---

The **hierarchical equality task** takes four objects as input and asks whether the first pair is equal exactly when the second pair is: the label is true if the first two objects are equal and the last two are equal together, or the first two are unequal and the last two are unequal together, and false otherwise. The definition fixes the data, the four objects, and the target, the label, together. A symbolic solution computes the equality of the first pair and of the second pair as two intermediate values, and then compares them.

```quote
A basic equality task is to determine whether a pair of objects are the same ($x=y$). A hierarchical equality task is to determine whether a pair of pairs of objects have identical relations: $(w=x)=(y=z)$. Specifically, the input to the task is two pairs of objects and the output is $\mathsf{True}$ if both pairs are equal or both pairs are unequal and $\mathsf{False}$ otherwise.
```

## Remarks

- The source represents each object by a randomly initialized vector (Section 4.1).
- The same task and the same tree-structured solution are used as the worked example of constructive abstraction in [[geiger2025causal]] (Section 2.6), with a handcrafted network in place of a trained one.
- The source writes the four objects as `w`, `x`, `y` and `z`; this note does not repeat those letters, because $x$ and $y$ are the input and the label of the wiki.
