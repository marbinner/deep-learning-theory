---
type: result
summary: For a regular model, the code length of each universal code the survey reviews is at most the negative log-likelihood plus half the number of parameters times the log of the sample size, with a constant that does not grow.
rigor: proved
kind: theorem
provenance: published
source: "[[grunwald2019minimum]]"
locator: "Section 2.2, Eq. (14)"
assumes: ["[[Regular parametric model]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Stochastic complexity]]"]
uses: ["[[Universal distribution]]"]
review: draft
---

Let $\mathcal{M} = \{q_\theta : \theta \in \Lambda\}$ be a [[Regular parametric model|regular]] $k$-dimensional parametric model, where $k$ is the number of its parameters, and let $u$ be one of the universal codes the survey reviews — the [[Normalized maximum likelihood distribution|normalized maximum likelihood]], Bayesian, two-part, prequential, switch or reverse-information-projection code — with the luckiness function, prior, discretization or estimator that the survey requires for it. Then for every regular data sequence $z_1, z_2, \dots$ there is a constant $C$, which depends on the model and the sequence but not on the sample size, such that for every $n$

$$-\log u(z^n) \ \le \ -\log q_{\hat\theta_{\mathrm{ml}}}(z^n) + \frac{k}{2} \log n + C ,$$

where $\hat\theta_{\mathrm{ml}}$ is the maximum likelihood estimate of the sample. The inequality is the MDL or BIC expansion: the code length of each of these codes exceeds the negative log-likelihood of the best distribution in the model by at most half the number of parameters times the logarithm of the sample size.

```quote
Now let $\bar{p}$ be defined relative to a single parametric model ${\cal M}$. It turns out that all universal codes we mentioned have in common
that, for ‘sufficiently regular’ $k$-dimensional parametric models, the log-likelihood for given data $z^{n}$
satisfies the following celebrated asymptotics, often called the MDL or BIC expansion: for all
‘sufficiently regular’ data sequences $z_{1},z_{2},\ldots$, there exists
a constant $C\in{\mathbb{R}}$ independent of $n$ such that for all $n$:

$$-\log\bar{p}(z^{n})\leq-\log p_{{\hat{\theta}_{\text{\sc ml}}}(z^{n})}(z^{n})+\frac{k}{2}\log n+C.$$

(14)

For $\bar{p}^{\text{\sc nml}}$ and $\bar{p}^{\text{\sc bayes}}$, this holds for any choice of luckiness function $v$ and prior $w$ that is continuous and strictly positive on the parameter space $\Theta$.
```

> [!notation]
> - $\hat\theta_{\mathrm{ml}}$ — the maximum likelihood estimate of the sample.
> - $C$ — a constant that depends on the model and the data sequence but not on the sample size.

## Proof

The source states the expansion in Section 2.2 and reports that for the normalized maximum likelihood and Bayesian universal distributions it holds for any luckiness function or prior that is continuous and strictly positive on the parameter space. It does not reproduce a proof.

## Remarks

- The source gives a sharper form for the normalized maximum likelihood distribution, in which the constant is $\frac{k}{2} \log \frac{n}{2\pi}$ plus the integral of the luckiness function against the square root of the determinant of the Fisher information matrix over the parameter space, up to a term that vanishes as the sample size grows. That integral is what the stochastic complexity converges to, and the source reports that it was shown essentially by Rissanen (1996) for a constant luckiness function and by Suzuki and Yamanishi (2018) for a general one.
- The inequality is an equality up to a constant for the normalized maximum likelihood, Bayesian and two-part universal distributions; for the prequential one it holds in expectation.
- The result says nothing about how the model is fitted to data: it compares two code lengths for the same sample, and it holds for every sample size.
- The result holds for no model system or architecture: a regular parametric model is a family of distributions, and a network is not one.
