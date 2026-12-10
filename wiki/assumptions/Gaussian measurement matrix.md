---
type: assumption
aliases: [i.i.d. Gaussian measurement matrix, Gaussian sensing matrix]
summary: The measurement matrix of a linear inverse problem has independent standard Gaussian entries, scaled so that its rows have unit variance.
axis: data
source: "[[donoho2009message]]"
locator: "Section I-A"
frameworks: ["[[Approximate message passing]]"]
review: draft
---

The measurement matrix $A$ of the linear model $y = A x^\star$ has independent entries, each distributed as $\mathcal{N}(0, 1/n)$.

```quote
For the moment, we assume the entries $A_{ij}$ of the measurement matrix are independent and identically distributed normal ${\sf N}(0,1/n)$.
```

> [!notation]
> - $A$ — the measurement matrix of the linear model $y = A x^\star$: an $n \times N$ matrix with $n < N$, whose entries are independent $\mathcal{N}(0, 1/n)$.
> - $N$ — the number of unknowns of the measurement model: the length of the signal $x^\star$.

## Remarks

- The source models the interference that the signal suffers from the other coordinates as a Gaussian vector with variance $\lVert x^\star \rVert^2 / n$, but only as a heuristic for plain iterative thresholding that it takes literally only "formally" (Section I-D); it does not connect the $1/n$ scaling to the form of the state-evolution map.
- The source relaxes the Gaussianity of the entries only numerically: it reports that the phase transitions are unchanged for other random matrix ensembles — columns uniform on the sphere, Rademacher entries, and partial Fourier measurements, and only for the signed signal model (Sections III-C, -S) — and proves nothing beyond the Gaussian case.