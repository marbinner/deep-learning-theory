---
type: definition
kind: object
summary: The distribution over functions that Bayes' rule gives from a prior over functions and the requirement that a function fits the training sample exactly.
source: "[[mingard2021sgd]]"
locator: "Section 2.2, Eq. (2)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $S$ be a training sample and let $V$ be a prior over functions, such as the [[Volume of a function in parameter space|volume]] that random parameters induce. The **Bayesian posterior over functions** assigns to each function $f$ that fits every example of $S$ the probability

$$P_{\mathrm{B}}(f \mid S) = \frac{V(f)}{Z(S)}, \qquad Z(S) = \sum_{f \text{ fits } S} V(f),$$

and zero to every function that does not fit $S$. This is Bayes' rule with the 0-1 likelihood that is one when $f$ agrees with the labels of $S$ and zero otherwise, so that the posterior is the prior restricted to the functions consistent with the sample and renormalized. The normalizing constant $Z(S)$ is the marginal likelihood of the sample.

```quote
Consider a supervised learning problem with training data $S$ corresponding to the exact values of the function which we wish to infer (i.e. no noise). This formulation corresponds to a $0$-$1$ likelihood $P(S|f)$, indicating whether the data is consistent with the function. [...] We then assume the prior $P(f)$ corresponds to the one defined in Section 2.1. Bayesian inference then assigns a Bayesian posterior probability $P_{\textrm{B}}(f|S)$ to each $f$ by conditioning on the data according to Bayes rule
```

> [!notation]
> - $P_{\mathrm{B}}(f \mid S)$ — the Bayesian posterior probability of the function $f$ given the training sample $S$.
> - $Z(S)$ — the marginal likelihood of the sample: the total prior volume of the functions that fit it.

## Remarks

- The source writes the prior as `P(f)`; it is $V(f)$ here, and the two are the same quantity ([[Volume of a function in parameter space]]).
- Because the likelihood is 0-1, every function consistent with $S$ has the same likelihood, and all the variation of the posterior over those functions comes from the prior. The source states this in Section 2.2.
- The definition conditions on the inputs of $S$ and treats them as fixed; the source writes this convention explicitly.
