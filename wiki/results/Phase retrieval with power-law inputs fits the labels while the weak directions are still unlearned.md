---
type: result
summary: "In phase retrieval with power-law input variances, gradient flow escapes in a time of order log d and then reaches a small prediction error in a time free of d, while the error of the weights is still at its initial level."
rigor: proved
kind: theorem
provenance: published
source: "[[braun2025fast]]"
locator: "Theorem 1 and Proposition 4, Appendices B and C"
assumes: ["[[Gaussian covariates with a power-law covariance spectrum of unit trace]]", "[[A phase retrieval signal drawn from a Gaussian and scaled to unit variance of its projection]]", "[[Gradient flow of one squared neuron on the population squared loss of phase retrieval]]", "[[Unit-norm start with overlaps of order one over the square root of the dimension in anisotropic phase retrieval]]", "[[Input dimension large at a fixed exponent of the covariance]]", "[[Squared loss]]"]
uses: ["[[Phase retrieval (definition)]]"]
models: ["[[Phase retrieval]]", "[[Learning a single neuron]]"]
about: ["[[Late discovery of a weak feature]]", "[[Learning order from the data distribution]]"]
review: draft
---

Learn the labels $y = \langle x, \theta^\star \rangle^2$ with the model $\langle x, \theta \rangle^2$ by gradient flow on the population squared loss, for Gaussian inputs whose variances fall as $i^{-a}$ with $a > 1$ and add up to one. The loss depends on the weights only through two overlaps, $\theta_t^\top \Sigma \theta_t$ and $\theta_t^\top \Sigma \theta^\star$, and it is zero when both have absolute value one. For $d$ large and an accuracy $\varepsilon \gtrsim d^{-(a-1)/2}$ there are times

$$T_1 = O(\log d), \qquad T_2 = T_1 + O(1) + O\bigl(\varepsilon^{-2a/(a-1)} \log(1/\varepsilon)\bigr)$$

such that both overlaps are above a positive constant at $T_1$, and both are at least $1 - \varepsilon$ in absolute value at $T_2$. At $T_2$ the error of the weights is still close to that of the zero vector:

$$\left| \frac{1}{d} \min_{\pm} \lVert \theta_{T_2} \pm \theta^\star \rVert^2 - \frac{1}{d}\lVert \theta^\star \rVert^2 \right| \lesssim \left(\frac{\varepsilon^{-a}}{d}\right)^{1/3} + \left(\frac{\log d}{d}\right)^{1/3}.$$

```quote
Under mild conditions on initialization (e.g. $s(0)\asymp d^{-1/2}$), there exist stopping times $T_{1}=O(\log d)$, $T_{1}^{\prime}=T_{1}+O(1)$, and $T_{2}=T_{1}^{\prime}+O(\varepsilon^{-2a/(a-1)}\log(1/\varepsilon))$ such that: [...] Up to time $T_{2}$, while the summary statistics are still converging, the MSE shows almost no decrease and stays essentially at its initial level.
```

> [!notation]
> - $a$ — the exponent with which the input variances fall.
> - $\varepsilon$ — the accuracy to which the two overlaps are asked to reach one.
> - $T_1$ — the time at which the overlaps have left zero.
> - $T_2$ — the time at which both overlaps are within $\varepsilon$ of one.

## Proof

In the source, Appendices B and C. The overlaps $\theta_t^\top \Sigma \theta^\star$, $\theta_t^\top \Sigma^2 \theta^\star$, … form an infinite list, and the equation of each contains the next. For isotropic inputs the first two overlaps are enough; here no finite number is (Proposition 3). The source solves the list as a linear equation in a space of sequences, and reduces it to one integral equation for the first overlap. This gives exponential growth at a rate that does not shrink with $d$, and so the time $\log d$. The later phase is controlled by how much of the overlap lies in directions of small variance.

## Remarks

- **What is slow.** The gradient along direction $i$ is multiplied by the variance $\gamma_i$. The few directions with large variance are learned first. They are enough for a small prediction error, because the other directions hardly change the output.
- **The time to a small loss does not grow with $d$** apart from the escape, but it grows as a power of $1/\varepsilon$, and the power is larger for $a$ closer to one. The source compares this with isotropic inputs, for which the last phase is exponentially fast.
- The theorem in the source gives the size of $\theta_0^\top \Sigma \theta_0$ as an example of the condition on the start. The condition that the proof uses, Assumption A1, is about $\theta_0^\top \Sigma \theta^\star$, and this note follows it.
- The loss has no local minimum other than $\pm \theta^\star$ (Proposition 2).
- [[In phase retrieval with power-law inputs the weight error falls along the spectrum after the labels are fitted]] says what happens after $T_2$.
