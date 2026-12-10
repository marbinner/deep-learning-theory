---
type: result
summary: In a high-dimensional limit with centered kernels a small linear perturbation of the dot-product kernel, the Deep RFM feature Gram matrix converges exponentially per layer to the collapsed Gram matrix of the one-hot labels.
rigor: proved
kind: theorem
provenance: published
source: "[[beaglehole2024average]]"
locator: "Theorem 5.3"
models: ["[[Kernel ridge regression]]"]
assumes: ["[[High-dimensional data with a full-rank Gram matrix]]", "[[Centered kernels with a small linear perturbation]]", "[[Recursive feature machine]]"]
shows: ["[[Neural collapse]]"]
about: ["[[Average gradient outer product]]"]
review: draft
---

Let the [[Deep recursive feature machine]] run on a dataset with one-hot labels and all kernels and feature maps chosen as in the centered-kernel setting, with no ridge parameter, in the source's modified iteration, which scales the data by a fixed factor at each layer instead of normalizing it at each iteration. Then there is a universal constant such that for any allowed error, provided the predictor kernel's perturbation parameter is small enough relative to the feature-map kernel's perturbation parameter and to the sample size, the data Gram matrix at each layer converges to the collapsed Gram matrix $Y^\top Y$ geometrically: for all layers,

$$\lVert\tilde X_{l+1}^\top \tilde X_{l+1} - Y^\top Y\rVert \;\le\; (1-\varepsilon)\,\lVert\tilde X_{l}^\top \tilde X_{l} - Y^\top Y\rVert + O(\widehat{\lambda}^2 \lambda_{\mathrm{map}}^{-2}),$$

where $\tilde X_l$ are the features of layer $l$ after the projection onto the square root of the average gradient outer product and the scaling of the modified iteration, and $Y$ the matrix of one-hot labels. The bound implies exponential convergence to the within-class variability collapse and the simplex equiangular tight frame property (neural collapse, NC1 and NC2) up to an error of order $L \widehat{\lambda}^2 \lambda_{\mathrm{map}}^{-2}$, where $L$ is the depth.

> [!notation]
> - $\varepsilon$ — the allowed error of the convergence rate of the Deep RFM features; the source takes any $\varepsilon$ between zero and one, provided the predictor kernel's perturbation is small enough relative to it.

```quote
Suppose we apply Deep RFM on any dataset $X$ with labels $Y\in\mathbb{R}^{N\times K}$ choosing all $\{\Phi_{l}\}_{l}$ and $\{k_{l}\}_{l}$ as the feature map $\Phi_{\mathrm{map}}$ and kernel $\widehat{k}$ above, with no ridge parameter ($\gamma=0$). Then, there exists a universal constant $C>0$, such that for any $0<\epsilon\leq 1$, provided $\widehat{\lambda}\leq\frac{C\lambda_{\mathrm{map}}}{2(1+\lambda_{\mathrm{map}}^{-1})n}(1-\epsilon)$, and for all layers $l\in\{2,\ldots,L\}$ of Deep RFM, $\displaystyle\|\tilde{X}_{l+1}^{\top}\tilde{X}_{l+1}-Y^{\top}Y\|\leq(1-\epsilon)\|\tilde{X}_{l}^{\top}\tilde{X}_{l}-Y^{\top}Y\|+O(\widehat{\lambda}^{2}\lambda_{\mathrm{map}}^{-2}).$ [...] This theorem immediately implies exponential convergence to NC1 and NC2 up to error $O(L\widehat{\lambda}^{2}\lambda_{\mathrm{map}}^{-2})$, a small value determined by the parameters of the problem.
```

## Remarks

- The theorem is about the [[Deep recursive feature machine]], a kernel machine, not about a trained neural network; the step from the machine to the network goes through [[Neural feature ansatz]], which the source treats as empirically supported rather than proved ([[beaglehole2024average]] reports correlations of about $0.74$ at the end of training for MLP and ResNet).
- The iteration the theorem analyzes is a modification of the algorithm the [[Deep recursive feature machine]] defines: instead of normalizing the data at each iteration, it scales the data by a fixed value at each iteration, which controls the norms of the data and is easier to analyze (Section 5.1, where the source writes the scale as `kappa^-1`).
- The mechanism is that a linear kernel collapses the data in one layer, and a small non-linear deviation makes the first layer partially collapse; in subsequent layers the data Gram matrix resembles the collapsed one enough that the non-linear kernel solution behaves like the linear one, giving further convergence. The collapsed Gram matrix is a fixed point of the iteration.
- The two conditions, [[High-dimensional data with a full-rank Gram matrix]] and [[Centered kernels with a small linear perturbation]], are the price of the statement; the source notes that full rank is needed only for collapse in every layer starting from the first, and that for collapse starting at any later layer it is enough that the smallest eigenvalue of the corresponding feature map is bounded away from zero.
- The exponential rate the theorem predicts is consistent with the exponential rate observed empirically for Deep RFM, and with the exponential rate observed in deep neural networks (the source cites He and Su, 2022).