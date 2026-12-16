---
type: result
summary: "For sub-Gaussian distributions and a ReLU discriminator class with bounded layer norms, the empirical neural net distance is within an explicit constant times n_mu^(-1/2)+n_nu^(-1/2) of the true distance with high probability."
rigor: proved
kind: theorem
provenance: published
source: "[[ji2018minimax]]"
locator: "Theorem 3; Corollary 3"
assumes: ["[[Sub-Gaussian distributions with bounded mean and variance]]", "[[Neural network discriminator with bounded layer weights]]", "[[Independent samples from a distribution]]", "[[Rectified linear activation]]"]
uses: ["[[Neural net distance]]"]
independent-of: [target, initialization, objective, algorithm, regime]
quantity: ["[[Neural net distance]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $\mu$ and $\nu$ belong to the [[Sub-Gaussian distributions with bounded mean and variance|unbounded-support sub-Gaussian class with mean-norm bound Gamma and sub-Gaussian scale tau]], and let $\hat\mu_{n_\mu}$ and $\hat\nu_{n_\nu}$ be the empirical distributions of $n_\mu$ and $n_\nu$ [[Independent samples from a distribution|independent samples]]. Let $\mathcal{F}_{nn}$ be a [[Neural network discriminator with bounded layer weights|depth L feed-forward ReLU discriminator class]] with layer Frobenius norm bounds $M_F(l)$ and no biases, where $L$ is its depth. For $\delta>0$ satisfying

$$\sqrt{6d}\,\min\{n_\mu,n_\nu\}\sqrt{n_\mu^{-1}+n_\nu^{-1}} \ge 4\sqrt{\log(1/\delta)},$$

with probability at least $1-\delta$,

$$\bigl\lvert d_{\mathcal{F}_{nn}}(\mu,\nu) - d_{\mathcal{F}_{nn}}(\hat\mu_{n_\mu},\hat\nu_{n_\nu}) \bigr\rvert \le 2\Gamma \prod_{l=1}^{L} M_F(l)\left(\sqrt{6L\log 2+5d/4}+\sqrt{2d\log(1/\delta)}\right)\left(n_\mu^{-1/2}+n_\nu^{-1/2}\right),$$

where $d_{\mathcal{F}_{nn}}$ is the [[Neural net distance|neural net distance]] of the class.

> [!notation]
> - $\mu$, $\nu$ — the two distributions in the sub-Gaussian class.
> - $\hat\mu_{n_\mu}$, $\hat\nu_{n_\nu}$ — the empirical distributions of those samples.
> - $\delta$ — the failure probability of the bound.
> - $\Gamma$ — the bound on the norm of the mean of each distribution.
> - $M_F(l)$ — the Frobenius norm bound on the weight matrix of layer $l$ (and on the output weight vector for $l=L$).

```quote
#### Theorem 3 ( unbounded-support sub-Gaussian class $\mathcal{P}_{\text{uB}}$).
Let $\mathcal{F}_{nn}$ be the set of neural networks defined by (4), and suppose that two distributions $\mu,\nu\in\mathcal{P}_{\text{uB}}$ and $\hat{\mu}_{n},\hat{\nu}_{m}$ are their empirical measures. For a constant $\delta>0$ satisfying $\sqrt{6h}\min\{n,m\}\sqrt{m^{-1}+n^{-1}}\geq 4\sqrt{\log(1/\delta)}$, we have
(I) If the parameter set is $\mathcal{W}_{F}$ and each activation function satisfies $\sigma_{i}(\alpha x)=\alpha\sigma_{i}(x)$ for all $\alpha>0$ (e.g., ReLU or leaky ReLU), then with probability at least $1-\delta$ over the randomness of $\hat{\mu}_{n}$ and $\hat{\nu}_{m}$,
$\displaystyle|d_{\mathcal{F}_{nn}}(\mu,\nu)$
$\displaystyle-d_{\mathcal{F}_{nn}}(\hat{\mu}_{n},\hat{\nu}_{m})|$
$\displaystyle\leq$
$\displaystyle 2\Gamma_{\text{uB}}\prod_{i=1}^{d}M_{F}(i)\prod_{i=1}^{d-1}L_{i}\left(\sqrt{6d\log 2+5h/4}+\sqrt{2h\log(1/\delta)}\right)\left(n^{-1/2}+m^{-1/2}\right).$
[...]
#### Corollary 3 .
Theorem 3 is directly applicable to ReLU networks with $L_{i}=1$ for $i=1,\ldots,d$.
```

## Proof

In the source, the bound follows from a concentration inequality for sub-Gaussian vectors and a Rademacher complexity bound for the ReLU network class; the proof is in Appendices C and D of [[ji2018minimax]].

## Remarks

- The source writes the depth of the network as `d` and the input dimension as `h`, so its product over $i=1,\dots,d$ and its `\sqrt{h}` are written here with $L$ and $d$. Its sample sizes are `n` and `m`; this note writes $n_\mu$ and $n_\nu$ because $m$ is the width in the wiki.
- The factor $\prod_{l=1}^{L}M_F(l)$ is the product of the Frobenius norm bounds of the layers; the source's activation Lipschitz factors $L_i$ are all one for ReLU, by Corollary 3.
- The source also states the same rate for the bounded-support sub-Gaussian class (Theorem 4) and for the `\|\cdot\|_{1,\infty}` parameter bounds (Theorem 3(II)).
