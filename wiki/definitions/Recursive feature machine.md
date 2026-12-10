---
type: definition
kind: procedure
aliases: [RFM]
summary: A kernel machine that alternates kernel regression with a Mahalanobis kernel and an update of the feature matrix to the average gradient outer product of the fitted predictor.
axis: [architecture, algorithm]
source: "[[radhakrishnan2022mechanism]]"
locator: "Algorithm 1"
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let $k(x, x'; M)$ be a kernel that depends on a positive semi-definite matrix $M$ through the Mahalanobis distance $\lVert x - x' \rVert_M^2 = (x-x')^\top M (x-x')$, and let $T$ be the number of iterations. The **Recursive Feature Machine** (RFM) starts from $G_0 = I$ and iterates, for $t = 0, \dots, T-1$:

1. fit the kernel regression with coefficients $k(X, X; G_t)^{-1} y$ on the training inputs $X$ and labels $y$, and form the predictor $\hat f^{(t)}(x) = k(x, X; G_t)\, k(X, X; G_t)^{-1} y$;
2. update the feature matrix to the [[Average gradient outer product (definition)|average gradient outer product]] of the fit, $G_{t+1} = G(\hat f^{(t)})$.

It returns the coefficients of the regression and the final feature matrix $G_T$. The kernel is the Laplace kernel $k(x, x'; M) = \exp(-\text{bandwidth} \times \lVert x - x' \rVert_M)$ in the source; the [[mallinar2024emergence|grokking paper]] uses the quadratic and Gaussian Mahalanobis kernels and raises the AGOP to a matrix power $s = 1/2$ at step 2.

```quote
We now alternate between using kernel regression with the kernel function, $K_{M}$, to estimate a predictor and using the average gradient outer product to update the feature matrix, $M$. We refer to the resulting algorithm, presented in Algorithm 1, as a Recursive Feature Machine (RFM). [...] $M=I_{d\times d}$ $\triangleright$ Initialize $M$ to be the identity matrix
```

> [!notation]
> - $T$ — the number of iterations of the Recursive Feature Machine. Here $T$ counts iterations, not training time.
> - $M$ — the positive semi-definite matrix that sets the Mahalanobis distance of the kernel. Here $M$ stands for the metric of the kernel, not for a width or a norm.
> - $s$ — the matrix power that the grokking paper raises the average gradient outer product to at step 2; it takes the value $1/2$ there.

## Remarks

- The machine gives feature learning to a kernel machine, which by itself has none: the features are not fixed in advance but are read off the average gradient outer product of the predictor fitted at the current features, and the cycle repeats. The source presents it as the algorithmic form of the [[Neural feature ansatz]].
- The regression step is kernel regression with the current kernel; with no ridge it interpolates the training labels, as in the source's Algorithm 1 (the coefficients are the labels times the inverse of the kernel matrix), and with a ridge penalty it is [[Kernel ridge regression (definition)|kernel ridge regression]].
- The source's Algorithm 1 updates $M$ to the AGOP itself; the grokking paper raises it to the power $s = 1/2$, which is the square root of the AGOP, and its experiments use that power. The [[Deep recursive feature machine]] applies the square root at each of its layers.
- On tabular data the machine reached state-of-the-art results over 150 datasets in the source, and it groks modular arithmetic tasks in [[mallinar2024emergence]]; both are reported as results of those papers, not of this definition.