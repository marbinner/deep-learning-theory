---
type: assumption
summary: There is a teacher model that generates the binary labels for any input drawn from the data distribution, so the classification task is realizable.
axis: target
source: "[[buzu2024uniform]]"
locator: "Section 2, Data"
review: draft
---

There is a teacher model that generates the binary labels for any input drawn from the data distribution $\mathcal{D}$, so the distribution is realizable.

```quote
Since we are interested in realizable models we assume there exists a teacher model, $h^{\star}$, generating binary labels, i.e. $h^{\star}(\mathbf{x})\in\{\pm 1\}$ for any $\mathbf{x}\sim\mathcal{D}$.
```

## Remarks

- For the neural-network bounds the teacher is also a quantized network that is narrower than the student with the same depth (Section 4).
