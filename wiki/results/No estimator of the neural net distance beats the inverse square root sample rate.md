---
type: result
summary: "Any estimator of the neural net distance of ReLU networks on sub-Gaussian data has worst-case error at least 0.08 times the layer-norm product times max(n_mu^(-1/2), n_nu^(-1/2))."
rigor: proved
kind: corollary
provenance: published
source: "[[ji2018minimax]]"
locator: "Corollary 1"
assumes: ["[[Sub-Gaussian distributions with bounded mean and variance]]", "[[Neural network discriminator with bounded layer weights]]", "[[Independent samples from a distribution]]", "[[Rectified linear activation]]"]
uses: ["[[Neural net distance]]"]
independent-of: [target, initialization, objective, algorithm, regime]
quantity: ["[[Neural net distance]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $\mu$ and $\nu$ belong to the [[Sub-Gaussian distributions with bounded mean and variance|unbounded-support sub-Gaussian class with mean-norm bound Gamma]], and let $\mathcal{F}_{nn}$ be a [[Neural network discriminator with bounded layer weights|depth L ReLU discriminator class]] with layer Frobenius norm bounds $M_F(l)$ and [[Rectified linear activation|rectified linear units]]. Any estimator $\hat d$ of the [[Neural net distance|neural net distance]] $d_{\mathcal{F}_{nn}}(\mu,\nu)$ built from $n_\mu$ [[Independent samples from a distribution|independent samples]] from $\mu$ and $n_\nu$ from $\nu$ satisfies

$$\inf_{\hat d}\ \sup_{\mu,\nu\in\mathcal{P}_{\mathrm{uB}}} \mathbb{P}\left\{\left\lvert d_{\mathcal{F}_{nn}}(\mu,\nu)-\hat d\right\rvert \ge 0.08\,\Gamma\prod_{l=1}^{L}M_F(l)\max\{n_\mu^{-1/2},n_\nu^{-1/2}\}\right\} \ge \frac{1}{4},$$

so no estimator has worst-case error of a smaller order than $\max\{n_\mu^{-1/2},n_\nu^{-1/2}\}$.

> [!notation]
> - $\mu$, $\nu$ — the two distributions in the sub-Gaussian class.
> - $\hat d$ — an estimator of the neural net distance built from those samples.
> - $\Gamma$ — the bound on the norm of the mean of each distribution.
> - $M_F(l)$ — the Frobenius norm bound on the weight matrix of layer $l$ (and on the output weight vector for $l=L$).
> - $\mathcal{P}_{\mathrm{uB}}$ — the unbounded-support sub-Gaussian class.

```quote
#### Corollary 1 .
Under the setting of Theorem 1, suppose each activation function is ReLU, i.e., $\sigma_{i}(z)=\max\{0,z\},\,i=1,2,...,d-1$. For the parameter set $\mathcal{W}_{F}$ and all $m,n\geq 1$, we have
$\displaystyle\inf_{\hat{d}({n,m})}\sup_{\mu,\nu\in\mathcal{P}_{\text{uB}}}\mathbb{P}\left\{\left|d_{\mathcal{F}_{nn}}(\mu,\nu)-\hat{d}({n,m})\right|\geq 0.08\,\Gamma_{\text{uB}}\prod_{i=1}^{d}M_{F}(i)\max{\left(n^{-1/2},m^{-1/2}\right)}\right\}\geq\frac{1}{4}.$
The same result holds for the parameter set $\mathcal{W}_{1,\infty}$ by replacing $M_{F}(i)$ with $M_{1,\infty}(i)$.
```

## Proof

In the source, the lower bound uses Le Cam's method with two sub-Gaussian distributions whose expectations differ on a ReLU network, and specializes the constant `C(\mathcal{P}_{\mathrm{uB}})` to ReLU networks in Appendix A of [[ji2018minimax]].

## Remarks

- The source writes the depth as `d`, the sample sizes as `n` and `m`, and the mean bound as `\Gamma_{\text{uB}}`; this note writes $L$, $n_\mu$, $n_\nu$, and $\Gamma$ to match the wiki notation.
- The constant $0.08\,\Gamma\prod_{l}M_F(l)$ depends on the network class through the product of layer norm bounds; the rate in the sample sizes is $\max\{n_\mu^{-1/2},n_\nu^{-1/2}\}$.
- The same lower bound holds for the `\|\cdot\|_{1,\infty}` parameter set with $M_F(i)$ replaced by $M_{1,\infty}(i)$, and for sub-Gaussian distributions with bounded support (Corollary 2 of the source).
