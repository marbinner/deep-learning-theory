---
type: result
summary: In a deep multilayer perceptron with independent Haar orthogonal weights, the S-transform of the limit spectrum of the layerwise Jacobian is the product of the S-transforms of its layers' factors.
rigor: proved
kind: theorem
provenance: published
source: "[[collins2022asymptotic]]"
locator: "Corollary 5.1"
assumes: ["[[Independent Haar orthogonal weights]]"]
independent-of: [data, target, objective, algorithm]
uses: ["[[S-transform]]", "[[Asymptotic freeness]]", "[[Input-output Jacobian]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Free probability and random matrices]]"]
review: draft
---

> [!notation]
> - $J^{(l)}$ — the layerwise input-output Jacobian of the first $l$ layers of the network.
> - $D^{(l)}$ — the diagonal matrix of the activation derivative at layer $l$, the derivative of the activation applied entrywise at the layer's pre-activations.
> - $\xi^{(l)}$ — the limit spectral distribution of $J^{(l)} (J^{(l)})^\top$ as the width tends to infinity, in the paper's notation $\xi_\ell$.
> - $\nu^{(l)}$ — the limit spectral distribution of the squared activation derivative $(D^{(l)})^2$ at layer $l$, in the paper's notation $\nu_\ell$.
> - $\mathrm{w}^{(l)}$ — the deterministic scale of the $l$-th layer's Haar orthogonal weight matrix, the factor by which it multiplies every vector.
> - $z$ — the argument of the transforms, a complex number off the real axis.

Let a [[Multilayer perceptron]] of depth $L$ have width $N$ at every layer, each weight matrix drawn independently from the Haar probability measure on the orthogonal group and scaled by a deterministic constant $\mathrm{w}^{(l)}$ ([[Independent Haar orthogonal weights]]), and let the activation satisfy the paper's conditions (a1)–(a5). Let $J^{(l)} = D^{(l)} W^{(l)} \cdots D^{(1)} W^{(1)}$ be the layerwise [[Input-output Jacobian|input-output Jacobian]], $D^{(l)}$ the diagonal matrix of the activation derivative at layer $l$, and let $\xi^{(l)}$ and $\nu^{(l)}$ be the limit spectral distributions of $J^{(l)} (J^{(l)})^\top$ and of $(D^{(l)})^2$ as $N \to \infty$ — the source states that the existence of the limit spectral distribution of each $J_\ell$ "is supported by Proposition 4.2", which does not assume the existence of the limit joint distribution of the activation Jacobians. Then, in the limit of large width, the [[S-transform]] of $\xi^{(l)}$ is the product of the S-transforms of the factors,

$$S_{\xi^{(l)}}(z) = \frac{1}{(\mathrm{w}^{(1)})^2 \cdots (\mathrm{w}^{(l)})^2}\, S_{\nu^{(1)}}(z) \cdots S_{\nu^{(l)}}(z),$$

for every layer $l = 1, \dots, L$: the spectrum of the whole layerwise Jacobian is computed from the spectra of the factors by multiplying their S-transforms, layer by layer.

```quote
Let $\xi_{\ell}$ be the limit spectral distribution as $N\to\infty$ of $J_{\ell}J_{\ell}^{\top}$. Then for each $\ell=1,\dots,L$, it holds that [...] $S_{\xi_{\ell}}(z)=\frac{1}{\sigma_{w,1}^{2}\dots\sigma_{w,\ell}^{2}}S_{\nu_{1}}(z)\cdots S_{\nu_{\ell}}(z).$ [...] Corollary 5.1 is a resolution of an unproven result in [18], and it enables us to compute the deep limit $S_{\xi_{L}}(z)$ as $L\to\infty$.
```

## Proof

The source proves it in Section 5.1 of [[collins2022asymptotic]], by induction on the number of layers: the base case is $J^{(1)} (J^{(1)})^\top = \sigma_{w,1}^2 (D^{(1)})^2$, so that $S_{\xi_1}(z) = \sigma_{w,1}^{-2} S_{\nu_1}(z)$, and the inductive step invokes Proposition 4.2 — $W^{(\ell+1)\top} W^{(\ell+1)} = \sigma_{w,\ell+1}^2 I$ and the tracial condition — and multiplies the S-transform of the previous layer's product by that of the new factor.

## Remarks

- The formula is the multiplicative property of the [[S-transform]] applied to a whole network; it is the exact version of the formula that [[pennington2017resurrecting]] use (their Eq. (12)). The source states that Corollary 5.1 "is a resolution of an unproven result in [18]" — its reference [18] being Pennington, Schoenholz and Ganguli, "The emergence of spectral universality in deep networks" (AISTATS 2018), a paper this wiki has no note for. The freeness of the Haar orthogonal case, [[The layer matrices and activation Jacobians of a multilayer perceptron with Haar orthogonal weights are asymptotically free]], is what makes the product formula a theorem rather than an assumption.
- The product runs over the weight scales and the squared activation derivatives of the layers, so the spectrum of the whole Jacobian is determined by the spectra of the individual layers; with the weights identically distributed and the layers' pre-activation distributions the same (which the paper's identical-activation, identical-scale setting gives), all the factors are equal and the S-transform is an $L$-th power of one layer's.
- The source states the corollary in the wide limit at fixed depth, and then lets the depth tend to infinity to study dynamical isometry; the formula itself is for each finite layer, and the product over the layers is where the depth enters.
- The corollary adds no condition on the joint law of the activation Jacobians beyond the Haar orthogonal weights: the source says the existence of the limit spectral distribution of each $J_\ell$ "is supported by Proposition 4.2", and the result that precedes Proposition 4.2 states that it "does not assume the existence of the limit joint moments", unlike Theorem 4.1, which does assume that $(D_{1},\dots,D_{L})$ has the limit joint distribution almost surely.