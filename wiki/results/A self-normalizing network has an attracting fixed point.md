---
type: result
summary: With a scaled exponential linear unit at the paper's constants, the layer-to-layer map of the mean and the variance of the activations has a stable, attracting fixed point near zero mean and unit variance.
rigor: proved
kind: theorem
provenance: published
source: "[[klambauer2017self]]"
locator: "Theorem 1"
assumes: ["[[Self-normalizing network activation]]", "[[Unit weight moments at initialization]]"]
independent-of: [data, target, objective, algorithm, regime]
about: ["[[Activation functions]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the activation be [[Self-normalizing network activation|a scaled exponential linear unit]] with the constants $\alpha_{\mathrm{01}} \approx 1.6733$ and $\lambda_{\mathrm{01}} \approx 1.0507$. Restrict the mean and the variance of the activations of a layer, and the two weight moments of a unit, to the intervals

$$\mu \in [-0.1,\, 0.1], \qquad \omega_{\mathrm{w}} \in [-0.1,\, 0.1], \qquad \nu \in [0.8,\, 1.5], \qquad \tau_{\mathrm{w}} \in [0.95,\, 1.1],$$

which together define the domain of the layer-to-layer map $\chi$. Then for $\omega_{\mathrm{w}} = 0$ and $\tau_{\mathrm{w}} = 1$ the map $\chi$ has the stable fixed point $(\mu, \nu) = (0, 1)$, and for other values of $\omega_{\mathrm{w}}$ and $\tau_{\mathrm{w}}$ it has a stable and attracting fixed point that depends on them and lies in $\mu \in [-0.03106,\, 0.06773]$ and $\nu \in [0.80009,\, 1.48617]$. Every point of the domain converges to that fixed point when $\chi$ is applied again and again.

> [!notation]
> - $\mu$, $\nu$ — the mean and the variance, across the units of one layer, of its activations.
> - $\tilde\mu$, $\tilde\nu$ — the mean and the variance of the activations of the layer above it.
> - $\chi$ — the layer-to-layer map: it takes the mean and the variance of a layer's activations to those of the layer above.
> - $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$ — the sum of the weights of one unit and the sum of their squares.

```quote
We assume $\alpha=\alpha_{\rm 01}$ and $\lambda=\lambda_{\rm 01}$.
We restrict the range of the variables to the following intervals
$\mu\in[-0.1,0.1]$,
$\omega\in[-0.1,0.1]$,
$\nu\in[0.8,1.5]$, and
$\tau\in[0.95,1.1]$,
that define the functions’ domain $\Omega$.
For $\omega=0$ and $\tau=1$, the mapping Eq. (3)
has the stable
fixed point $(\mu,\nu)=(0,1)$, whereas for other $\omega$ and $\tau$ the mapping Eq. (3)
has a stable and
attracting fixed point depending on $(\omega,\tau)$ in the
$(\mu,\nu)$-domain: $\mu\in[-0.03106,0.06773]$ and
$\nu\in[0.80009,1.48617]$.
All points within the $(\mu,\nu)$-domain converge when
iteratively applying the mapping Eq. (3) to this fixed point.
```

## Proof

The source gives a proof sketch in Section 2 and the detailed proof in its Appendix A3.1. By the Banach fixed-point theorem it is enough to show that $\chi$ contracts on the domain and that $\chi$ maps the domain into itself. For the first, the largest singular value of the Jacobian of $\chi$ is computed from an explicit formula for a $2 \times 2$ matrix and bounded by one on a fine grid over the domain, with the values between grid points bounded through the mean value theorem applied to the derivatives with respect to $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$, $\mu$ and $\nu$; the evaluation is computer-assisted, and the source checks it with an error-propagation analysis of its implementation. At the fixed point $(0, 1)$ with $\omega_{\mathrm{w}} = 0$ and $\tau_{\mathrm{w}} = 1$ the spectral norm of the Jacobian is $0.7877$. For the second, bounds on the mean and the variance of the layer above give that the image of the domain lies in it.

## Remarks

- The four intervals are conditions of the theorem, on the activations of a layer and on the weight moments of a unit. They are numbers of one paper and not conditions of the wiki, so the statement gives them in its text.
- The moments are the ones the source computes under the assumptions it states for them: that the activations of the layer below are independent and share a mean and a variance, and that the net input of a unit is approximately Gaussian by the central limit theorem. The theorem is about that map, not about a trained network.
- The source says that it cannot guarantee that the mean and the variance remain inside the domain, and that is what [[A scaled exponential linear unit bounds the variance of a layer from above]] and [[A scaled exponential linear unit bounds the variance of a layer from below]] do outside it.
- The source writes `f` for a general activation and `selu` for this one; its `mu`, `nu`, `omega` and `tau` are $\mu$, $\nu$, $\omega_{\mathrm{w}}$ and $\tau_{\mathrm{w}}$ here, as they are in [[Self-normalizing feed-forward network]].