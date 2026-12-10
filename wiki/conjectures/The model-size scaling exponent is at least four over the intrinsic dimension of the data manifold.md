---
type: conjecture
summary: For a rectified network with a squared loss, the exponent of the loss's power law in the number of parameters is at least about four over the intrinsic dimension of the data manifold, with equality expected in the generic case.
status: open
provenance: published
source: "[[sharma2020neural]]"
locator: "Section 1.2, Prediction 1, Eq. (1.2), and Section 2.2"
assumes: ["[[Data on a manifold of intrinsic dimension d]]", "[[Noiseless Lipschitz target function]]", "[[Rectified linear activation]]", "[[Squared loss]]", "[[The dataset is effectively infinite]]"]
uses: ["[[Power-law scaling of the test loss]]"]
shows: ["[[Neural scaling laws]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Predicting scaling exponents from data]]"]
review: draft
---

Let the inputs lie on [[Data on a manifold of intrinsic dimension d|a data manifold of intrinsic dimension]] $d_{\mathrm{ID}}$, let the labels be a [[Noiseless Lipschitz target function|Lipschitz target]] on it, and let a network with [[Rectified linear activation|rectified linear units]] fit the target with the [[Squared loss]], in [[The dataset is effectively infinite|the underfitting regime]] where the sample does not limit the loss and where training reaches a low loss. Then in the range of the number $p$ of parameters in which the risk falls as [[Power-law scaling of the test loss|a power law]] $R(p) \propto p^{-\alpha}$, the exponent is at least about

$$\alpha \gtrsim \frac{4}{d_{\mathrm{ID}}},$$

with equality expected in the generic case. The paper states the same bound for a cross-entropy or KL loss (Section 1.2).

```quote
Prediction: In the range of $N$ where the loss scales as $L(N)\propto\frac{1}{N^{\alpha}}$, we predict $\alpha\propto\frac{1}{d}$, where $d$ is the intrinsic dimension of the data manifold for the dataset and task in question. If the network is composed of ReLU non-linearities and the loss is mean squared error or cross-entropy (or KL divergence), we predict

$\displaystyle\alpha\gtrsim\frac{4}{d}$

(1.2)

with equality expected in the generic case.
```

## Remarks

- The paper calls the step from its toy calculation to networks "conjectural" (Section 2.2). What is proved is the toy calculation of [[Piecewise-linear approximation on a d-dimensional manifold gives a model-size exponent of four over d]]; the extension to a trained network is the conjecture.
- The inequality is not an equality in general. The paper says that a target with a non-generic, simple structure can make the loss fall faster, so that $\alpha$ is larger than $4/d_{\mathrm{ID}}$, and that a product data manifold with a sum of targets gives an exponent set by the largest dimension of a factor (Section 2.2.1).
- The paper writes the number of parameters as `N` and the intrinsic dimension as `d`; this note writes $p$ and $d_{\mathrm{ID}}$.
- The same prediction is stated for a cross-entropy or KL loss. This note records the squared-error case as its condition; the cross-entropy case is the same inequality with a different objective.
- The intrinsic dimension is not observed, so a test of the conjecture needs an estimator of it. The paper's own measurements use nearest-neighbour distances between activation vectors (Section 2.3).
