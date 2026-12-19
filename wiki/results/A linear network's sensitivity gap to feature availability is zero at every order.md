---
type: result
summary: "In the kernel regime of a linear network on the two-feature Gaussian mixture, the sensitivity gap between the two features is zero at every order of the availability derivative."
rigor: proved
kind: theorem
provenance: published
source: "[[hermann2024foundations]]"
locator: "Theorem 3"
assumes: ["[[Two latent Gaussian features with one amplified as a shortcut]]", "[[A small input covariance in the two-feature Gaussian mixture]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
independent-of: [initialization, objective, algorithm]
shows: []
about: ["[[Feature discovery under competition]]"]
review: draft
---

Consider a two-layer fully connected network with a linear activation, trained in the kernel regime on the two-feature data of [[Two latent Gaussian features with one amplified as a shortcut]], with the small-covariance asymptotic of [[A small input covariance in the two-feature Gaussian mixture]]. Let $\zeta_{\mathrm{s}}$ and $\zeta_{\mathrm{c}}$ be the sensitivities of the prediction to the amplifications of the shortcut and core features: the derivative of order $\mathrm{ord} \geq 1$ of the alignment between the prediction of the network and that of the network whose amplifications are scaled by a diagonal scaling matrix, with respect to the scaling factor of each feature, evaluated at unit scaling. The theorem says that for a linear network the sensitivity gap $|\zeta_{\mathrm{s}}| - |\zeta_{\mathrm{c}}|$ is always zero, for any order and regardless of the values of the amplifications $\mathrm{a}_s$ and $\mathrm{a}_c$: a linear network in this setting is unbiased to feature availability.

```quote
In a linear network, $|\zeta_{1}|-|\zeta_{2}|$ is always zero for any choice of $m\geq 1$ and regardless of the values of $a_{1}$ and $a_{2}$.
```

> [!notation]
> - $\zeta$ — the sensitivity of the prediction to the amplification of a feature: the source's $\zeta_{1}$ and $\zeta_{2}$, with its theory's indices $1$ and $2$ for the two features; this note writes them $\zeta_{\mathrm{s}}$ and $\zeta_{\mathrm{c}}$.
> - $\mathrm{b}$ — the diagonal scaling matrix applied to the amplifications in the alignment, the source's scaling matrix whose entries are the scaling factors of the shortcut and core features; the sensitivity is taken at the identity scaling, where each scaling factor equals one.
> - $\mathrm{ord}$ — the order of the derivative of the alignment: the source's $m$; the wiki reserves $m$ for a width, so this note writes the order upright.
> - $\gamma$ — the alignment between the prediction of the network and that of the network whose amplifications are scaled: their normalized inner product under the data distribution (equation (5) of [[hermann2024foundations]]).

## Proof

The source proves it in its Appendix H.1 (as Theorem 5 there): with the linear kernel the kernel operator has a single non-zero eigenvalue (its Theorem 1), the expansion of the prediction has one term, and, under the small-covariance asymptotic of [[A small input covariance in the two-feature Gaussian mixture]] — the source's Laplace-like approximation of the integral, which its Appendix H uses — the derivative of the alignment with respect to each amplification vanishes at unit amplification, so $\zeta_{1} = \zeta_{2} = 0$ and the gap is zero at every order.

## Remarks

- The theorem is about the kernel regime of two-layer fully connected networks on the two-feature Gaussian mixture, with the small-covariance asymptotic and the kernel computed in the two-dimensional latent space; it says nothing about a trained finite network outside that setting, and the source's experiments (Section 4) show that a finite nonlinear network can prefer the more-available feature.
- The source states the theorem twice, in its main text (Theorem 3) and in its Appendix H.1 (Theorem 5, with the proof); this note quotes the main-text statement.
- The theorem is the negative counterpart of [[A ReLU network's first non-zero sensitivity gap to feature availability is at order nine]]: there the gap is zero up to order eight and non-zero at order nine, with a sign that reads off which feature the network prefers.
- On [[Feature discovery under competition]]: in the setting of this result — a linear network in the kernel regime on the two-feature Gaussian mixture of [[Two latent Gaussian features with one amplified as a shortcut]], under the small-covariance asymptotic — it rules an answer out: the sensitivity gap $|\zeta_{\mathrm{s}}| - |\zeta_{\mathrm{c}}|$ is zero at every order for any values of the amplifications $\mathrm{a}_s$ and $\mathrm{a}_c$, so in the source's words a linear network in this regime is unbiased to feature availability; the theorem is about the alignment sensitivity of the kernel-regime prediction, not about the probe-based shortcut bias of trained finite networks.