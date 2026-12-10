---
type: result
summary: With a scaled exponential linear unit at the paper's constants and a variance in the stated interval, one more layer maps the variance to a smaller one, so it cannot grow without bound across layers.
rigor: proved
kind: theorem
provenance: published
source: "[[klambauer2017self]]"
locator: "Theorem 2"
assumes: ["[[Self-normalizing network activation]]", "[[Unit weight moments at initialization]]"]
independent-of: [data, target, objective, algorithm, regime]
about: ["[[Activation functions]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the activation be [[Self-normalizing network activation|a scaled exponential linear unit]] with the constants $\alpha_{\mathrm{01}}$ and $\lambda_{\mathrm{01}}$. Let the mean and the variance of the activations of a layer and the weight moments of a unit lie in the intervals

$$-1 \le \mu \le 1, \qquad -0.1 \le \omega_{\mathrm{w}} \le 0.1, \qquad 3 \le \nu \le 16, \qquad 0.8 \le \tau_{\mathrm{w}} \le 1.25 .$$

Then the variance $\tilde\nu$ of the layer above, as the map $\chi$ gives it, is strictly smaller than the variance of the layer below:

$$\tilde\nu(\mu, \omega_{\mathrm{w}}, \nu, \tau_{\mathrm{w}}, \alpha_{\mathrm{01}}, \lambda_{\mathrm{01}}) < \nu .$$

> [!notation]
> - $\mu$, $\nu$ — the mean and the variance, across the units of one layer, of its activations.
> - $\tilde\mu$, $\tilde\nu$ — the mean and the variance of the activations of the layer above it.
> - $\chi$ — the layer-to-layer map: it takes the mean and the variance of a layer's activations to those of the layer above.
> - $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$ — the sum of the weights of one unit and the sum of their squares.

```quote
For $\lambda=\lambda_{\rm 01}$, $\alpha=\alpha_{\rm 01}$
and the domain $\Omega^{+}$:
$-1\leqslant\mu\leqslant 1$,
$-0.1\leqslant\omega\leqslant 0.1$,
$3\leqslant\nu\leqslant 16$, and
$0.8\leqslant\tau\leqslant 1.25$,
we have for the mapping of the variance
${\tilde{\nu}}(\mu,\omega,\nu,\tau,\lambda,\alpha)$ given in Eq. (5):
${\tilde{\nu}}(\mu,\omega,\nu,\tau,\lambda_{\rm 01},\alpha_{\rm 01})<\nu$.
```

## Proof

The source refers to its Appendix A3.2 for the proof.

## Remarks

- What the source draws from the theorem is that when the variance is mapped across many layers, a variance in $[3, 16]$ is mapped below $3$, so that every fixed point of $\chi$ has a variance below $3$; it says this rules out exploding gradients, since mapping the variance across layers to a high value is what an exploding gradient is.
- The interval on the variance, $[3, 16]$, and the intervals on the mean and on the weight moments are conditions of the theorem and numbers of this paper. They are given here in the statement's text.
- [[A self-normalizing network has an attracting fixed point]] covers variances in $[0.8, 1.5]$ and [[A scaled exponential linear unit bounds the variance of a layer from below]] covers variances in $[0.02, 0.16]$; the three intervals leave the variances between $1.5$ and $3$ to none of them.
- The source writes `nu` for the variance and `lambda`, `alpha` for the two constants of the activation; here they are $\nu$, $\lambda_{\mathrm{s}}$ and $\alpha_{\mathrm{s}}$. The symbol $\Omega^{+}$ of the source is the set of the four intervals above.