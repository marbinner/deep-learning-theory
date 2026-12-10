---
type: assumption
summary: The input dimension is at least the number of training samples, and the initial data Gram matrix has its smallest eigenvalue bounded away from zero.
axis: [data, regime]
source: "[[beaglehole2024average]]"
locator: "Assumptions 5.1 and 5.2"
review: draft
---

The data has dimension $d$ at least the number of training samples $n$, $d \ge n$, and the Gram matrix of the initial data, $X^\top X$, has smallest eigenvalue at least some positive constant. The source states these as two assumptions, that the data is high dimensional and that the data is full rank; this note states both, because the theorem that uses them (Theorem 5.3 of [[beaglehole2024average]]) uses both at once.

```quote
Assumption 5.1 (Data is high dimensional) . [...] We assume that the data has dimension $d\geq n$. [...] Assumption 5.2 (Data is full rank) . [...] We assume that the initial data Gram matrix $X_{1}^{\top}X_{1}$ has minimum eigenvalue at least $\lambda_{\phi}>0$.
```

## Remarks

- The source writes the lower bound on the smallest eigenvalue of the initial data Gram matrix with a lambda subscripted by phi; this note keeps it in words, because the wiki reserves the lambda symbol for penalties.
- The source notes that these two conditions are needed only for neural collapse in every layer of Deep RFM starting from the first; for collapse starting at any later layer, it is enough that the smallest eigenvalue of the corresponding feature map is bounded away from zero, which needs the number of features at that layer to exceed the number of data points, a condition routinely satisfied by overparameterized networks.
- Full rank of the Gram matrix is what makes the relaxation of parametrized kernel ridge regression of [[The collapsed Gram matrix is the unique optimum of relaxed parametrized kernel ridge regression]] without loss of generality: with full column rank data, optimizing over non-negative kernel matrices with ones on the diagonal is the same as optimizing over the Mahalanobis kernels.
- The condition is on the data and the sizes together, which is why its `axis` names both parts.