---
type: assumption
summary: A divergence can always be estimated within epsilon from n samples of its second argument, uniformly over all pairs of distributions.
axis: objective
source: "[[gulrajani2020towards]]"
locator: "Remark 1"
review: draft
---

A divergence $d_{\mathrm{eval}}$ on pairs of distributions can always be estimated with error less than $\varepsilon$ using only $n$ points sampled from its second argument: there is an estimator $\hat d_{\mathrm{eval}}$ such that

$$\bigl\lvert \hat d_{\mathrm{eval}}(\mu, \hat\nu_n) - d_{\mathrm{eval}}(\mu, \nu) \bigr\rvert < \varepsilon$$

for all pairs of distributions $\mu$ and $\nu$, where $\hat\nu_n$ is the empirical distribution of $n$ points sampled from $\nu$.

```quote
If $D(p,q)$ is a divergence which can always be estimated with error less than $\epsilon$ using only $m$ points sampled from $q$ [...] By this, we mean that there exists a function $\hat{D}$ satisfying $|\hat{D}(p,\hat{q}_{m})-D(p,q)|<\epsilon$ for all $p,q$.
```

> [!notation]
> - $\hat d_{\mathrm{eval}}$ — the estimator of the divergence from the sample of the second argument.
> - $\mu$, $\nu$ — the two distributions whose divergence is estimated.
> - $\hat\nu_n$ — the empirical distribution of $n$ points sampled from $\nu$.
> - $\varepsilon$ — the error bound of the estimator.

## Remarks

- The source writes the divergence as `D`, its estimator as `\hat{D}`, the distributions as `p` and `q`, the empirical version as `\hat{q}_m`, and the sample size as `m`. This note writes them $d_{\mathrm{eval}}$, $\hat d_{\mathrm{eval}}$, $\mu$, $\nu$, $\hat\nu_n$, and $n$, because the wiki reserves `D` for the discriminator and `p` for the parameter count.
- The source notes that this condition is slightly too restrictive but clarifies the intuition; it is a condition on the evaluation divergence, which is the objective in the setup of [[gulrajani2020towards]].
