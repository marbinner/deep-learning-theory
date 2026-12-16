---
type: assumption
summary: The perturbation radius is bounded by a constant and smaller than the margin of the training data, so every example keeps a positive margin under the worst-case perturbation.
axis: data
source: "[[chen2021benign]]"
locator: "Assumption 4.1"
review: draft
---

The perturbation radius $\varepsilon$ is upper bounded by a constant $R_{\max}$ and is smaller than the standard data margin $\bar\gamma$ of the training sample,

$$\varepsilon \le \min\{R_{\max}, \bar\gamma\},$$

so every training example keeps a positive margin after the worst-case perturbation inside its ball, and the weight vector that attains the adversarial margin is well defined.

> [!notation]
> - $\varepsilon$ — the radius of the perturbation ball, as in [[Adversarial training]].
> - $\bar\gamma$ — the standard data margin of the training sample: the smallest margin $y_i w^\top x_i$ over the unit-norm weight vectors of the norm that defines the perturbation set, as in [[Margin (definition)]].
> - $R_{\max}$ — the constant that upper bounds the perturbation radius: the radii the theorems cover are the ones below it. The source writes it with the bare letter R, which the wiki's registry reserves for the risk.

```quote
Assumption 4.1. The adversarial perturbation radius $\epsilon$ is upper bounded by a constant $R$ and is smaller than the $\ell_{p}$ data margin $\bar{\gamma}$, i.e., $\epsilon\leq\min\{R,\bar{\gamma}\}$.
```

## Remarks

- The bound $\varepsilon \le \bar\gamma$ says the radius is small compared with the separability of the data: an example whose clean margin is below the radius can be pushed across the separating hyperplane by the adversary, and then no classifier can be right on its whole ball. The source gives the motivation in the same words: the radius should be "small input perturbations which can be ignored by human beings" (Section 4.1).
- The margin $\bar\gamma$ is the standard margin of [[Margin (definition)]] measured on the training sample, with the norm that defines the perturbation set: the smallest $y_i w^\top x_i$ over the unit-norm weight vectors of that norm. It is not a property of the distribution alone but of the sample drawn from it.
- The constant $R_{\max}$ rules out radii that grow with the dimension or the sample size; the theorems of [[chen2021benign]] hold for every fixed radius below it.