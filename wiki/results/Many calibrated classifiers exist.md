---
type: result
summary: For any measurable function of the input, the conditional distribution of the label given that function is a calibrated classifier.
rigor: proved
kind: proposition
provenance: published
source: "[[vaicenavicius2019evaluating]]"
locator: "Proposition 1, Section 3"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
shows: ["[[Calibration of a probabilistic classifier]]"]
about: ["[[Calibration]]"]
review: draft
---

Let the label space be $\mathcal{Y}$ with $C$ classes, and let $h \colon \mathcal{X} \to \mathcal{Z}$ be any measurable function from inputs to a measurable space $\mathcal{Z}$. The map $g$ defined by

$$g(x) = \mathbb{P}\bigl(Y \in \cdot \mid h(X) = h(x)\bigr)$$

is a calibrated [[Calibration of a probabilistic classifier|probabilistic classifier]]: the conditional distribution of the label given a prediction is that prediction. If $h$ is a bijection, $g$ is the Bayes classifier, $g(x) = \mathbb{P}(Y \in \cdot \mid X = x)$; if $h$ is constant, $g$ predicts the marginal distribution of the label for every input.

```quote
Proposition 1 (Many calibrated classifiers). For any measurable function $ℎ ∶ 𝒳 → 𝒵$ , where $𝒵$ is some measurable space, the map $𝑔$ defined by $𝑔(𝑋) ∶= ℙ[𝑌 ∈ ⋅ | ℎ(𝑋)]$ is a calibrated probabilistic classifier. A proof of this statement is provided in Appendix A.2.
```

> [!notation]
> - $h$ — a measurable function of the input, through which the classifier reads it.
> - $\mathcal{Z}$ — a measurable space, the range of $h$.

## Proof

In the source, Appendix A.2. Since $g(X)$ is a function of $h(X)$, the sigma-algebra of $g(X)$ is contained in that of $h(X)$, and the tower property gives, for every class $k$,

$$\mathbb{P}\bigl(Y = k \mid g(X)\bigr) = \mathbb{E}\Bigl[\mathbb{P}\bigl(Y = k \mid h(X)\bigr) \,\Big|\, g(X)\Bigr] = \mathbb{E}\bigl[g(X)_k \mid g(X)\bigr] = g(X)_k .$$

Hence the conditional distribution of the label given $g(X)$ is $g(X)$, which is the defining condition of calibration.

## Remarks

- The proposition says that calibration is a weak requirement: every function of the input induces a calibrated classifier, and a constant function induces one that is calibrated but says nothing about the input. Calibration alone therefore does not make a classifier useful, and it does not identify the Bayes classifier.
- The source draws the two extremes: with a bijection $h$ the map is the ideal classifier, and with a constant $h$ it always predicts the marginal distribution of the label.
- This is the population statement, about the joint distribution of the input and the label; it names no architecture, no estimator and no sample size.
