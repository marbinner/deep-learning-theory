---
type: result
summary: The average generalization error of the Bayes predictive distribution of a singular model is the learning coefficient divided by the number of samples, to leading order.
rigor: proved
kind: theorem
provenance: published
source: "[[murfet2023deep]]"
locator: "Section 5, Eq. (5.2)"
assumes: ["[[Realizable truth]]", "[[Relatively finite variance]]", "[[Analytic negative log likelihood]]", "[[Sample size tending to infinity]]", "[[Bayes predictive distribution]]"]
independent-of: [architecture, initialization]
quantity: ["[[Generalization error of a predictor (definition)]]"]
uses: ["[[Learning coefficient (definition)]]"]
about: ["[[Singular learning theory]]"]
review: draft
---

Let the training set be a sample $S$ of $n$ examples drawn from the true distribution $\mathcal{D}$ of the data, let the model be a parametric family with parameter $\theta \in \mathbb{R}^p$ and prior density $\varrho(\theta)$, let the truth be [[Realizable truth|realizable]] by it, let its negative log likelihood be [[Analytic negative log likelihood|analytic]], and let the log density ratio have [[Relatively finite variance]]. Let $\Lambda$ be the [[Learning coefficient (definition)|learning coefficient]] of the triplet of the model, the truth and the prior. Then the [[Generalization error of a predictor (definition)|generalization error]] of the [[Bayes predictive distribution]] satisfies

$$\mathbb{E}\bigl[ G(\hat q) \bigr] = \frac{\Lambda}{n} + o\!\left(\frac{1}{n}\right) ,$$

as the sample size grows without bound, where the expectation is over the training sample and $\hat q$ is the predictive density that it gives.

```quote
By Watanabe (2009, Theorem 1.2 and Theorem 7.2), we have

$${\E}_{n}G(n)=\lambda/n+o(1/n)\text{ if \(\hat{q}_{n}\) is the Bayes predictive distribution,}$$

(5.2)

where $\lambda$ is the RLCT corresponding to the triplet $(p(y|x,\theta),q(y|x),\varphi(\theta))$.
```

## Proof

The source states the result and attributes it to Theorems 1.2 and 7.2 of Watanabe (2009), and sketches its derivation in Appendix A.4: the generalization error is the difference of the expected free energies at $n+1$ and at $n$ examples, and the free energy expands with the learning coefficient times the logarithm of the sample size, so the difference is the coefficient over the sample size ([[murfet2023deep]], Appendix A.4). The same result is Eq. (76) of [[watanabe2022recent]], where the generalization loss is written as the loss of the truth plus the coefficient over the sample size.

## Remarks

- The source writes the generalization error as `G(n)`, the predictive density as `\hat{q}_n(y|x)` and the coefficient as `\lambda`; here they are $G(\hat q)$, $\hat q$ and $\Lambda$.
- The statement is about the predictive distribution and not about a point estimate. For the maximum a posteriori estimate and the maximum likelihood estimate the source gives a leading term of the same order but with a constant in place of $\Lambda$, which it says is generally greater and which it identifies as the maximum of a Gaussian process ([[murfet2023deep]], Section 5, Eq. (5.3)).
- The error is measured as a divergence between densities, so a small error is a statement about the distribution that the predictor assigns and not about the squared error of a point prediction.
- The predictive distribution is intractable at the size of a network, and the source reports that the argument does not carry over to approximations of it without further theory: for an approximate Bayesian predictive distribution the free energy and the generalization error may have different coefficients ([[murfet2023deep]], Section 5).
