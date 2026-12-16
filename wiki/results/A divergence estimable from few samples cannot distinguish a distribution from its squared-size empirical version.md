---
type: result
summary: "If a divergence is estimable within epsilon from n samples of one distribution, then its values on a distribution and on an empirical version with n^2 points differ by less than 2 epsilon."
rigor: proved
kind: proposition
provenance: published
source: "[[gulrajani2020towards]]"
locator: "Remark 1"
assumes: ["[[Divergence estimable from a finite sample]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $d_{\mathrm{eval}}$ be a divergence that is [[Divergence estimable from a finite sample|estimable within epsilon from n samples]] of its second argument, uniformly over pairs of distributions. Let $\nu_{\mathrm{good}}$ be a model distribution and let $\nu_{\mathrm{bad}}$ be an empirical distribution of $n^2$ points drawn from $\nu_{\mathrm{good}}$. Then for any data distribution $\mu$,

$$\bigl\lvert d_{\mathrm{eval}}(\mu,\nu_{\mathrm{good}}) - d_{\mathrm{eval}}(\mu,\nu_{\mathrm{bad}}) \bigr\rvert < 2\varepsilon .$$

> [!notation]
> - $\mu$ — the data distribution, the first argument of the divergence.
> - $\nu_{\mathrm{good}}$ — a model distribution.
> - $\nu_{\mathrm{bad}}$ — an empirical version of $\nu_{\mathrm{good}}$ with $n^2$ points.
> - $\varepsilon$ — the estimation error of the divergence from $n$ points.

```quote
#### Remark 1 .
If $D(p,q)$ is a divergence which can always be estimated with error less than $\epsilon$ using only $m$ points sampled from $q$ [...] By this, we mean that there exists a function $\hat{D}$ satisfying $|\hat{D}(p,\hat{q}_{m})-D(p,q)|<\epsilon$ for all $p,q$., $q_{\textnormal{good}}$ is a model distribution, and $q_{\textnormal{bad}}$ is an empirical version of $q_{\textnormal{good}}$ with $m^{2}$ points, then $|D(p,q_{\textnormal{good}})-D(p,q_{\textnormal{bad}})|<2\epsilon$.
```

## Proof

In the source, a sample of $n$ points drawn with replacement from the $n^2$-point empirical distribution $\nu_{\mathrm{bad}}$ is quite likely to also be a valid sample from $\nu_{\mathrm{good}}$, because it is unlikely that a point of $\nu_{\mathrm{bad}}$ is sampled twice. Applying the estimator to that common sample bounds the difference of the two divergences by twice the estimation error (Remark 1 of [[gulrajani2020towards]]).

## Remarks

- The source writes the sample size `m`, the model distribution `q_{\textnormal{good}}`, the empirical version `q_{\textnormal{bad}}`, the data distribution `p`, and the divergence `D`; this note writes $n$, $\nu_{\mathrm{good}}$, $\nu_{\mathrm{bad}}$, $\mu$, and $d_{\mathrm{eval}}$.
- The consequence is that the number of samples needed to estimate a divergence is an upper bound on how much the divergence can detect a difference in diversity between a model distribution and its finite empirical version. A benchmark that must not be won by memorization therefore needs a divergence whose estimation requires a large sample relative to the training set (Section 3.3 of the source).
