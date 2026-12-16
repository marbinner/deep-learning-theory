---
type: definition
kind: procedure
aliases: ["QLEACE"]
summary: The closed-form, class-dependent transport map that sends every class to a common mean and covariance, those of the Gaussian Wasserstein barycenter of the per-class Gaussians with the class-conditional moments.
axis: algorithm
source: "[[quirke2025slowing]]"
locator: "Section 2.2, Theorem 2.6"
review: draft
---

**Quadratic LEACE** (QLEACE) is the class-dependent transport map that sends each class-conditional distribution to a distribution whose mean and covariance matrix equal those of the Gaussian Wasserstein barycenter of the Gaussians whose means and covariance matrices are those of the class-conditional distributions. Among maps that make every class's mean and covariance equal to a common choice, it minimizes the expected squared edit distance.

```quote
The theorems of Sec. 2.1 imply that our erasure function must ensure the class-conditional mean and covariance equal the unconditional mean and covariance, but they do not specify what these unconditional moments should be. [...] Using results from optimal transport theory, we derive the optimal unconditional mean and covariance matrix, as well as the optimal class-dependent quadratic concept erasure function. [...] Further, for each $i$, the optimal transport map from $\nu_{i}$ to the optimal $\mu_{i}$ is the optimal transport map from $\mathcal{N}(\mathbf{m}_{i},\mathbf{\Sigma}_{i})$ to $\mathcal{N}(\bar{\mathbf{m}},\bar{\mathbf{\Sigma})}$, as defined in Lemma 2.5.
```

## Remarks

- Unlike [[Least-squares concept erasure]], which applies the same affine map to every input, QLEACE depends on the class label of the point: the source notes that this can inject information about the label into higher-order statistics of the edited distribution (Section 2.3).
- The source assumes the class-conditional distributions have full-rank covariance matrices in Theorem 2.6.
