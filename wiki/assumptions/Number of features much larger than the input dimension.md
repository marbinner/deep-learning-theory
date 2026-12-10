---
type: assumption
summary: The number of features of the model grows faster than any constant multiple of the input dimension.
axis: regime
source: "[[baek2023asymptotics]]"
locator: "Section 3.2"
review: draft
---

With $m$ the number of features and $d$ the input dimension, $m/d \to \infty$: the number of parameters grows faster than any constant multiple of the number of samples and of the input dimension.

```quote
- 1.

Highly overparameterized models where $\psi_{1}\to\infty$. The number of parameters grows faster than any constant multiple of the number of samples.
```

## Remarks

- [[baek2023asymptotics]] call it the highly overparameterized regime and describe it as the relevant one for modern deep learning; it is weaker than [[proportional asymptotics]], which fixes the ratio $m/d$ to a finite constant.
- A result under it says what happens in the limit of a feature count far above the sample count, where a risk that depends on the ratio of the two sizes has a limit of its own.