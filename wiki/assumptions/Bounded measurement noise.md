---
type: assumption
summary: The measurements are the noiseless linear measurements plus an unknown error vector whose Euclidean norm is at most a noise level.
axis: data
source: "[[candes2006stable]]"
locator: "Section 1.2"
review: draft
---

The measurements are $y = X \theta^\star + e$, where $e \in \mathbb{R}^n$ is an unknown error vector whose Euclidean norm is at most a given noise level.

```quote
More appropriately, we will assume instead that one is
given “noisy” data $y=Ax_{0}+e$, where $e$ is some unknown
perturbation bounded by a known amount $\|e\|_{\ell_{2}}\leq\epsilon$.
```

> [!notation]
> - $e$ — the measurement error vector: an unknown vector in $\mathbb{R}^n$ added to the noiseless measurements.

## Remarks

- The source writes `A` for the measurement matrix, `x_0` for the target signal and `\epsilon` for the bound on the error, and requires `\|e\|_{\ell_2} \le \epsilon`. This note writes $X$ and $\theta^\star$ and leaves the bound named the noise level, which is the parameter of [[Basis pursuit with a noise bound]] when the same bound is used by that estimator.
- The error vector is arbitrary within the bound, not random; no distribution is assumed on $e$.
