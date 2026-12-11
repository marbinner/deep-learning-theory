---
type: definition
kind: property
summary: A sudden, quick rise of the training loss, which the run may recover from or may not.
source: "[[wortsman2023small]]"
locator: "Section 4"
review: draft
---

A **loss spike** is a sudden, quick rise of the training loss above the level at which it stood before. A spike may be followed by a recovery to that level, as the spikes of the [[Edge of stability|edge of stability]] are, or by a [[Training divergence|divergence]] of the run when it does not recover.

```quote
For instance, we have primarily focused on instabilities that lead to a slow divergence, and we now summarize research on fast loss spikes. This instability is characterized by a quick increase in the loss that often eventually recovers.
```

## Remarks

- The definition fixes the shape of the curve, not its cause or its size. A spike of one step and a spike of a thousand steps are both loss spikes; what separates them is how the run continues.
- The name is used in the literature for rises of very different origin: the spikes of [[cohen2021gradient]] are the visible side of the [[Edge of stability]], those of [[cohen2022adaptive]] are the cycle by which [[Adam]] stays at its adaptive threshold, and those of [[dangelo2024why]] are a late-training divergence in reduced precision. The three are compared on [[Loss spikes and training instability]].
- A rise of the loss is not by itself evidence of a numerical fault. [[wortsman2023small]] distinguishes the fast spikes of this definition from the slow divergence of the instabilities it studies, and says that it studies the latter rather than the former.
