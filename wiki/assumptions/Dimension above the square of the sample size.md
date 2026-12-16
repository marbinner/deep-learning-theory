---
type: assumption
summary: The input dimension exceeds a constant times the maximum of the squared class-mean norm times the sample size and of the sample size squared times its logarithm, so the model has many more parameters than samples.
axis: regime
source: "[[chen2021benign]]"
locator: "Theorem 4.4"
review: draft
---

The dimension $d$ of the inputs and the sample size $n$ satisfy

$$d \ge C \cdot \max\bigl\{ n \lVert \mu \rVert_2^2 ,\ n^2 \log(n/\delta) \bigr\},$$

for a large enough absolute constant $C$ and a confidence parameter $\delta \in (0, 1)$, where $\mu$ is the class-mean vector of [[Adversarial training on a sub-Gaussian mixture with label flips]]. This is the dimension condition of Theorem 4.4 of [[chen2021benign]] alone: the same theorem also requires the sample size $n \ge C \log(1/\delta)$, the noise level $\eta < 1/C$ and the class-mean norm bound $\lVert \mu \rVert_2^2 \ge C \max\{ \log(n/\delta), \varepsilon \lVert \mu \rVert_q \}$, quoted below, and this note does not restate them. A [[Linear predictor|linear predictor]] in $d$ dimensions has $d$ trainable parameters, so the first term of the maximum already puts the model in the overparameterized regime, $d > n$, and the second term asks for more room still; the bound holds with probability at least $1 - \delta$.

> [!notation]
> - $C$ — an absolute constant of the conditions of [[chen2021benign]], required to be large enough: it appears in the bounds on the dimension, the sample size and the noise level.
> - $\delta$ — the confidence parameter of the bound: the statement holds with probability at least $1 - \delta$.
> - $\varepsilon$ — the radius of the perturbation ball, as in [[Adversarial training]]; the class-mean norm bound of the same theorem is written with it.
> - $q$ — the conjugate exponent of the perturbation norm $1/p + 1/q = 1$, as [[Small step sizes of gradient descent on the adversarial loss]] declares.

```quote
suppose the number of training samples $n\geq C\log(1/\delta)$, the dimension $d\geq C\cdot\max\{n\|\bm{\mu}\|_{2}^{2},n^{2}\log(n/\delta)\}$, the noise level $\eta<1/C$, and $\|\bm{\mu}\|_{2}^{2}\geq C\max\{\log(n/\delta),\epsilon\|\bm{\mu}\|_{q}\}$ for a large enough constant $C$.
```

## Remarks

- The class-mean norm $\lVert \mu \rVert_2$ appears in the condition, and so does the constant $C$, which the source requires to be large enough; this note states the shape of the condition and not its constants. The remaining conditions of [[Adversarial training on a sub-Gaussian mixture with label flips]] — the bounds on the perturbation radius, the total variance of the noise and the gradient-descent step sizes — hold on top of it.
- The condition is the overparameterization that [[chatterji2020finite]] need for the maximum-margin classifier on the same data model; the source cites it as the setting in which benign overfitting of noisy linear classifiers is studied (Section 2), and its own theorems add the perturbation radius to it.
- The condition says nothing about the width or depth of a network, because the source's classifier is linear; a deep network meets it only through its number of trainable parameters.