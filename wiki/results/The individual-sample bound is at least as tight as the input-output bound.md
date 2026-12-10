---
type: result
summary: The average of the per-example information bounds is never larger than the bound that uses the information between the whole sample and the hypothesis, for independent examples.
rigor: proved
kind: proposition
provenance: published
source: "[[bu2020tightening]]"
locator: "Proposition 2"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Sub-Gaussian loss for every hypothesis]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
about: ["[[Information-theoretic generalization bounds]]"]
uses: ["[[Input-output mutual information]]"]
review: draft
---

Let the training sample $S = (Z_1, \dots, Z_n)$ consist of $n$ examples drawn independently from a distribution ([[Training set drawn independently from the data distribution]]), and let the loss on one example be $\kappa$-sub-Gaussian for every hypothesis ([[Sub-Gaussian loss for every hypothesis]]). Then for every learning algorithm,

$$\frac{1}{n} \sum_{i=1}^{n} \sqrt{2\kappa^2 \, \mathrm{I}(f; Z_i)} \;\le\; \sqrt{\frac{2\kappa^2}{n} \, \mathrm{I}(S; f)} ,$$

so the bound of [[Generalization error is bounded by the individual-sample mutual information]] is never larger than the bound of [[Generalization error is bounded by the input-output mutual information]] on the same algorithm.

```quote
Suppose that $S=\{Z_{1},\cdots,Z_{n}\}$ consists of $n$ independent samples, and $\psi^{*-1}$ is a concave function, then [...] $\frac{1}{n}\sum_{i=1}^{n}\psi^{*-1}\bigg(I(W;Z_{i})\bigg)\leq\psi^{*-1}\bigg(\frac{I(S;W)}{n}\bigg)$.
```

## Proof

In the source. The chain rule of mutual information gives $\mathrm{I}(S; f) = \sum_i \mathrm{I}(f; Z_i \mid Z_1, \dots, Z_{i-1})$, and the independence of the examples makes each conditional information at least $\mathrm{I}(f; Z_i)$. Jensen's inequality for the concave square root turns the average of the square roots into the square root of the average.

## Remarks

- The source states the inequality for any concave function that plays the role of an inverse Legendre transform, and any independent sample; the square root is the case of a sub-Gaussian loss.
- The statement compares two upper bounds on the same quantity and says nothing about how close either is to the generalization gap; the source reports that for estimating the mean of a Gaussian vector the individual-sample bound decays as $1/\sqrt{n}$ while the gap itself decays as $1/n$.
