---
type: definition
kind: property
summary: A model outperforms training-set memorization under a divergence when the divergence from the data to the model is smaller than the divergence from the data to the empirical training distribution.
source: "[[gulrajani2020towards]]"
locator: "Definition 1"
review: draft
---

Let $d_{\mathrm{eval}}$ be a divergence between distributions, let $\mu$ be the data distribution, let $\hat\mu_n$ be the [[Empirical distribution of a finite sample|empirical distribution of a training sample]] of size $n$, and let $\nu$ be the distribution of a model. The model **outperforms training-set memorization** under $d_{\mathrm{eval}}$ if

$$d_{\mathrm{eval}}(\mu,\nu) < d_{\mathrm{eval}}(\mu,\hat\mu_n).$$

```quote
#### Definition 1 .
A model $q$ outperforms training set memorization under a divergence $D$ if $D(p,q)<D(p,\hat{p}_{\textnormal{train}})$.
```

> [!notation]
> - $\mu$ — the data distribution; $\hat\mu_n$ is its empirical version on the training sample.
> - $\nu$ — the distribution of the model whose score is compared with the memorizing baseline.

## Remarks

- The source writes the data distribution as `p`, the model as `q`, the divergence as `D`, and the training empirical distribution as `\hat{p}_{\textnormal{train}}`. This note translates them to $\mu$, $\nu$, $d_{\mathrm{eval}}$, and $\hat\mu_n$, because the wiki reserves `D` for the discriminator and `p` for the number of parameters.
- A model that memorizes the training set is $\nu = \hat\mu_n$; it ties this baseline by definition and cannot outperform it. The baseline is the criterion of [[gulrajani2020towards]] for whether an evaluation divergence can measure generalization beyond the training sample.
