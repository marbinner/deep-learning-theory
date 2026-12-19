---
type: assumption
summary: The probability that a hypothesis within excess risk of the best one disagrees with it grows at most linearly in that risk, with a constant, so the region where learners disagree stays small.
axis: data
source: "[[puchkin2022exponential]]"
locator: "Section 2"
review: draft
---

For a hypothesis class $\mathcal{F}$ of binary classifiers, the **disagreement coefficient** is

$$\theta_{\mathrm{dis}}(\varepsilon)=\sup_{g\in\mathcal{F},\,\varepsilon_0\geq\varepsilon}\frac{P_X\bigl(\mathrm{dis}(\{f\in\mathcal{F}:\lVert f-g\rVert_{L_1}\leq\varepsilon_0\})\bigr)}{\varepsilon_0}\lor 1,$$

where $\mathrm{dis}(A)$ is the set of inputs on which the classifiers of $A$ disagree with each other, $P_X$ is the marginal distribution of the inputs, and the supremum is over classifiers $g$ of the class and radii $\varepsilon_0$ at least $\varepsilon$. The assumption is that the disagreement coefficient is bounded, or grows slowly enough that the label bounds below stay small: the inputs on which any two nearly-optimal hypotheses disagree carry little probability mass, so a learner that only labels where the survivors of the class disagree learns from few labels.

```quote
The disagreement coefficient $\theta(\cdot)$ of Hanneke (2007) is defined as

$$\theta(\varepsilon)=\sup\limits_{g\in\mathcal{F},\varepsilon_{0}\geqslant\varepsilon}\frac{P_{X}(\dis(\{f\in\mathcal{F}:\|f-g\|_{L_{1}}\leqslant\varepsilon_{0}\}))}{\varepsilon_{0}}\lor 1.$$
```

> [!notation]
> - $\theta_{\mathrm{dis}}$ — the disagreement coefficient of the hypothesis class: the largest ratio of the probability of the disagreement region of the hypotheses within excess risk to that risk.
> - $\mathrm{dis}(A)$ — the set of inputs on which the classifiers of $A$ disagree with each other.
> - $P_X$ — the marginal distribution of the inputs.
> - $\varepsilon$ — the target excess risk at which the coefficient is read.
> - $\varepsilon_0$ — the radius of the ball of hypotheses around a classifier $g$ in the definition of the coefficient.
> - $g$ — a classifier of the hypothesis class at which the disagreement coefficient is read.
> - $A$ — a set of classifiers whose disagreement region is at issue.

## Remarks

- The source writes the coefficient as `\theta(\cdot)`, the class as `\mathcal{F}`, the marginal as `P_{X}` and the disagreement set as `\dis`; the wiki writes the coefficient $\theta_{\mathrm{dis}}$, because $\theta$ alone is the wiki's symbol for the trainable parameters, and keeps the rest of the formula as the source has it.
- The coefficient depends on the input distribution as well as the class: the source says the coefficient is bounded, for example, for threshold classifiers on the real line and homogeneous linear separators in $\mathbb{R}^d$ under a uniform distribution on the unit sphere (Hanneke, 2014) — a threshold classifier on the real line has no natural uniform distribution on a sphere, so the writers read the sphere-uniformity as attaching to the linear separators — while classes for which it grows quickly give label bounds no better than passive learning ([[puchkin2022exponential]], Section 1, after Theorem 1.2).
- This is the distribution-dependent condition; the distribution-free counterpart is a finite star number ([[hanneke2015minimax]]), which bounds the worst case over input distributions.