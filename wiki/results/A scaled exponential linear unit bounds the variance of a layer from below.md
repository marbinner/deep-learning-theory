---
type: result
summary: With a scaled exponential linear unit at the paper's constants and a small variance in a stated interval, one more layer maps the variance to a larger one, so it cannot shrink to nothing across layers.
rigor: proved
kind: theorem
provenance: published
source: "[[klambauer2017self]]"
locator: "Theorem 3"
assumes: ["[[Self-normalizing network activation]]", "[[Unit weight moments at initialization]]"]
independent-of: [data, target, objective, algorithm, regime]
about: ["[[Activation functions]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the activation be [[Self-normalizing network activation|a scaled exponential linear unit]] with the constants $\alpha_{\mathrm{01}}$ and $\lambda_{\mathrm{01}}$. Let the mean and the weight moments of a unit lie in $-0.1 \le \mu \le 0.1$ and $-0.1 \le \omega_{\mathrm{w}} \le 0.1$, and let the variance of a layer lie either in $0.02 \le \nu \le 0.16$ with $0.8 \le \tau_{\mathrm{w}} \le 1.25$, or in $0.02 \le \nu \le 0.24$ with $0.9 \le \tau_{\mathrm{w}} \le 1.25$. Then the variance $\tilde\nu$ of the layer above, as the map $\chi$ gives it, is strictly larger than the variance of the layer below:

$$\tilde\nu(\mu, \omega_{\mathrm{w}}, \nu, \tau_{\mathrm{w}}, \alpha_{\mathrm{01}}, \lambda_{\mathrm{01}}) > \nu .$$

> [!notation]
> - $\mu$, $\nu$ — the mean and the variance, across the units of one layer, of its activations.
> - $\tilde\mu$, $\tilde\nu$ — the mean and the variance of the activations of the layer above it.
> - $\chi$ — the layer-to-layer map: it takes the mean and the variance of a layer's activations to those of the layer above.
> - $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$ — the sum of the weights of one unit and the sum of their squares.

```quote
We consider $\lambda=\lambda_{\rm 01}$, $\alpha=\alpha_{\rm 01}$
and the domain $\Omega^{-}$:
$-0.1\leqslant\mu\leqslant 0.1$, and
$-0.1\leqslant\omega\leqslant 0.1$.
For the domain
$0.02\leqslant\nu\leqslant 0.16$
and $0.8\leqslant\tau\leqslant 1.25$ as well as for the domain
$0.02\leqslant\nu\leqslant 0.24$
and $0.9\leqslant\tau\leqslant 1.25$,
the mapping of the variance
${\tilde{\nu}}(\mu,\omega,\nu,\tau,\lambda,\alpha)$ given in Eq. (5)
increases:
${\tilde{\nu}}(\mu,\omega,\nu,\tau,\lambda_{\rm 01},\alpha_{\rm 01})>\nu$.
```

## Proof

The source refers to its Appendix A3.3 for the proof.

## Remarks

- What the source draws from the theorem is that the variance mapping has a lower bound: every fixed point of $\chi$ with $\tau_{\mathrm{w}} \ge 0.8$ has a variance above $0.16$, and with $\tau_{\mathrm{w}} \ge 0.9$ one above $0.24$; it says this rules out vanishing gradients, since mapping the variance across layers to a low value is what a vanishing gradient is.
- The theorem is stated for two intervals of the variance, and this note states it for both; the two are conditions on the same part of the setup and hold in turn.
- The source writes `nu` for the variance and `lambda`, `alpha` for the two constants of the activation; here they are $\nu$, $\lambda_{\mathrm{s}}$ and $\alpha_{\mathrm{s}}$. The symbol $\Omega^{-}$ of the source is the set of intervals above.