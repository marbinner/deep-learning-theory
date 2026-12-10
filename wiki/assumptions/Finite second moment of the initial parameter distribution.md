---
type: assumption
summary: The distribution of the parameters at initialization has a finite second moment, so the squared output weight, weight vector and bias have finite expectation.
axis: initialization
source: "[[na2025curse]]"
locator: "Section 3 and Theorem 4.3"
review: draft
---

The parameter distribution at initialization has a finite second moment: the integral of the squared output weight, of the squared norm of the incoming weight vector and of the squared bias, against that distribution, is finite. The statement that uses the assumption fixes the parameterization of a unit; the assumption says nothing else about the initial distribution.

```quote
For a Borel probability measure $\pi,$ we denote its second moment as $$N(\pi):=\int_{\mathbb{R}\times\mathbb{R}^{d}\times\mathbb{R}}a^{2}+\|w\|^{2}+b^{2}\pi(da\otimes dw\otimes db).$$ [...] if the parameter measures $\pi^{t}$ with $N(\pi^{0})<\infty$ evolve by the 2-Wasserstein gradient flow of either the population or the empirical risk
```

## Remarks

- The source writes the distribution at time $t$ as `\pi^{t}` and its second moment as `N(\pi)`; here the distribution is named in words, because $\pi$ is the circle constant throughout this wiki.
- The source's bound on the growth of the second moment is stated for it (Lemma 5.1), and it is what bounds the Barron norm of the function that the parameter measure represents (Lemma 5.3). The source does not say that it makes the gradient flow well defined: it says that the existence of the flow is not its focus (Section 1).
- It is a condition on the initialization and not on the parameterization: any initialization with a finite second moment meets it.
