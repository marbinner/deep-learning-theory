---
type: definition
kind: object
aliases: [Cold posterior, Temperized posterior]
summary: A posterior whose energy is divided by a temperature, or whose likelihood is raised to the inverse temperature, giving a sharper posterior when the temperature is below one.
source: "[[noci2021disentangling]]"
locator: "Section 2, Equation (3)"
uses: ["[[Posterior density of the parameters]]"]
review: draft
---

Let the training sample be $S$ with likelihood $\mathbb{P}(S\mid\theta)$ and let $\varrho(\theta)$ be the prior density of the parameters. The **tempered posterior** at temperature $T>0$ is the distribution

$$\mathbb{P}_T(\theta\mid S) \propto \mathbb{P}(S\mid\theta)^{1/T}\,\varrho(\theta)^{1/T}.$$

Some works temper only the likelihood, $\mathbb{P}_T(\theta\mid S)\propto \mathbb{P}(S\mid\theta)^{1/T}\varrho(\theta)$. At $T=1$ both forms are the [[Posterior density of the parameters|Bayesian posterior]]; for $T<1$ the distribution is sharper than the posterior and called a **cold posterior**, and for $T>1$ it is a warm posterior. As $T\to0$ the mass of the tempered posterior concentrates around the maximum a posteriori estimate. For a Gaussian prior the two forms differ only by a rescaling of the prior variance, so tuning the temperature can be equivalent to tuning the prior variance over a grid.

> [!notation]
> - $T$ — the temperature: values below one define cold posteriors and values above one warm posteriors.
> - $\varrho$ — the prior density of the parameters.

```quote
The “cold posterior effect” (CPE) states that
among all temperized posteriors $p({\bm{\theta}}|\mathcal{D})^{1/T}$ the best posterior predictive performance on holdout data is achieved at temperature $T<1$ (Wenzel et al.,, 2020).
Formally, tempering the posterior corresponds to a $1/T$-scaling of the potential energy function $U(\bm{\theta})$,

$$p(\bm{\theta}|\mathcal{D})^{1/T}\propto\exp\left(-\frac{1}{T}U(\bm{\theta})\right)\,,\quad\textnormal{where}\,\,\ U(\bm{\theta})=-\sum_{i=1}^{n}\log p(y_{i}|\bm{x}_{i},\bm{\theta})-\log p({\bm{\theta}}),$$

(3)

i.e., both the log-likelihood and the log-prior are scaled by ${1}/{T}$.
For $T=1$ we have the Bayes posterior, whereas
for $T\to 0$ we obtain a sequence of distributions which have their mass more and more confined around the MAP mode of the distribution (Leimkuhler et al.,, 2019).
We can thus think of the $T\to 0$ limit of posterior inference as MAP estimation.
```

## Remarks

- The source writes the training sample as $\mathcal{D}$ and the inverse temperature as $1/T$; this wiki writes the training sample as $S$ and keeps the temperature $T$.
- A likelihood-tempered posterior is not always a fully tempered posterior with a fixed prior: the two agree for Gaussian priors after a rescaling of the prior variance, as [[aitchison2021statistical]] and [[noci2021disentangling]] note.
