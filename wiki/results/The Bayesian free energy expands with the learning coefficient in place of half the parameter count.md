---
type: result
summary: The Bayesian free energy of a singular model is the sample loss at a true parameter times the number of samples, plus the learning coefficient times the logarithm of the number of samples, in place of half the parameter count.
rigor: proved
kind: theorem
provenance: published
source: "[[watanabe2022recent]]"
locator: "Section 5.2, Eqs. (52), (53)"
assumes: ["[[Realizable truth]]", "[[Relatively finite variance]]", "[[Analytic negative log likelihood]]", "[[Sample size tending to infinity]]"]
independent-of: [architecture, initialization, algorithm]
quantity: ["[[Bayesian free energy]]"]
uses: ["[[Learning coefficient (definition)]]"]
about: ["[[Singular learning theory]]"]
review: draft
---

Let the training set be a sample $S$ of $n$ examples drawn from the true distribution $\mathcal{D}$ of the data, let the model be a parametric family with parameter $\theta \in \mathbb{R}^p$ and prior density $\varrho(\theta)$, let the truth be [[Realizable truth|realizable]] by it, and let its negative log likelihood be [[Analytic negative log likelihood|analytic]] with [[Relatively finite variance]] of the log density ratio. Let $\Lambda$ be the [[Learning coefficient (definition)|learning coefficient]] of the triplet of the model, the truth and the prior, and let $\mu$ be its multiplicity. Then the [[Bayesian free energy]] satisfies

$$F_n = n \, \hat R(\theta^\star) + \Lambda \log n - (\mu - 1) \log\log n + \chi_n + o_p(1) ,$$

and in expectation

$$\mathbb{E}[F_n] = n \, R(\theta^\star) + \Lambda \log n - (\mu - 1) \log\log n + \mathbb{E}[\chi] + o(1) ,$$

as the sample size grows without bound, where $\theta^\star$ is a parameter at which the model reproduces the truth, $\hat R(\theta^\star)$ is the average negative log density of the sample at it, $R(\theta^\star)$ is the same average over the true distribution, and the random variable $\chi_n$ converges in distribution to $\chi$. The coefficient of the logarithm of the sample size is the learning coefficient and not half the parameter count: in a regular model whose prior is positive at a true parameter $\Lambda = p/2$ ([[watanabe2022recent]], Section 3), and in a strictly singular model whose truth is realizable $\Lambda \le p/2$ ([[murfet2023deep]], Section 3).

```quote
Second,
the asymptotic free energy, which is equal to
the minus log marginal likelihood, is derived.
By applying eq.(48) to eq.(17), it follows that

$\displaystyle F_{n}$
$\displaystyle=nL_{n}(\theta_{0})+\lambda\log n-(m-1)\log\log n$

$\displaystyle+\chi(\xi_{n})+o_{p}(1),$

(52)

$\displaystyle\mathbb{E}[F_{n}|q]$
$\displaystyle=nL(\theta_{0})+\lambda\log n-(m-1)\log\log n$

$\displaystyle+\mathbb{E}_{\xi}[\chi(\xi)]+o(1),$

(53)
```

> [!notation]
> - $\chi_n$ — the random variable of the second-order term of the free energy, whose limit in distribution is written $\chi$.

## Proof

In the source, in Section 5.2, Eqs. (52) and (53): it applies the renormalized posterior distribution of Section 5.1, Eq. (48), to the free energy, Eq. (17), and it attributes the result to Watanabe (2009) and Watanabe (2018). The two terms before the random one come from the volume of the parameters within a tolerance of the truth, which is proportional to the tolerance raised to $\Lambda$ with $(\mu-1)$ powers of its logarithm (Section 4.1, Eq. (36)), integrated against the posterior.

## Remarks

- The source writes the sample as $X^{n}$, the loss at the truth as `L_n(\theta_0)` and `L(\theta_0)`, the learning coefficient as `\lambda` and the multiplicity as `m`; here they are $S$, $\hat R(\theta^\star)$, $R(\theta^\star)$, $\Lambda$ and $\mu$. Its parameter dimension `d` is this wiki's $p$.
- The second-order term $\chi_n$ depends on the truth and on the prior and is not described by the coefficient: the coefficient fixes the leading term of the logarithm and nothing else.
- The result is about the evidence of the model, not about a predictor: it is the quantity that model selection by marginal likelihood minimizes. The difference of its expectation at $n+1$ and at $n$ examples is the expected generalization loss of the Bayes predictive distribution ([[watanabe2022recent]], Section 2), which is the learning coefficient over the sample size by [[The average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size]].
- It is the reason the Bayesian information criterion is not the right criterion for a network: that criterion uses half the parameter count, which is the coefficient of a regular model only ([[watanabe2022recent]], Section 5.2, and [[murfet2023deep]], Section 3).
