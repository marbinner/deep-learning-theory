---
type: result
summary: "In the kernel regime of a two-layer ReLU network on the two-feature Gaussian mixture, the sensitivity gap between the two features is zero up to order eight and first non-zero at order nine."
rigor: proved
kind: theorem
provenance: published
source: "[[hermann2024foundations]]"
locator: "Theorem 4"
assumes: ["[[Two latent Gaussian features with one amplified as a shortcut]]", "[[A small input covariance in the two-feature Gaussian mixture]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
independent-of: [initialization, objective, algorithm]
shows: []
review: draft
---

Consider a two-layer fully connected network with the rectified linear (ReLU) activation, trained in the kernel regime on the two-feature data of [[Two latent Gaussian features with one amplified as a shortcut]] under the small-covariance asymptotic of [[A small input covariance in the two-feature Gaussian mixture]], with the ReLU kernel replaced by its quadratic approximation. Let $\zeta_{\mathrm{s}}$ and $\zeta_{\mathrm{c}}$ be the sensitivities of the prediction to the amplifications of the shortcut and core features, as in [[A linear network's sensitivity gap to feature availability is zero at every order]]. The theorem says that the sensitivity gap $|\zeta_{\mathrm{s}}| - |\zeta_{\mathrm{c}}|$ is zero for every order up to eight, and first non-zero at order nine, where it equals $\frac{5670}{\lVert \mathrm{A}\mathrm{m}\rVert^{18}}(\mathrm{a}_s\,\mathrm{a}_c\,\mathrm{m}_s\,\mathrm{m}_c)^{8}(\mathrm{a}_s^2\,\mathrm{m}_s^2 - \mathrm{a}_c^2\,\mathrm{m}_c^2)$. The sign of the gap times the availability difference $(\mathrm{a}_s - \mathrm{a}_c)$ therefore reads off the direction of the bias, and it is positive exactly when $(\mathrm{a}_s^2\,\mathrm{m}_s^2 - \mathrm{a}_c^2\,\mathrm{m}_c^2)(\mathrm{a}_s - \mathrm{a}_c) > 0$: when the two features are equally predictive, the ReLU network is always biased toward the more available feature.

```quote
In a ReLU network, $|\zeta_{1}|-|\zeta_{2}|=0$ for any $1\leq m\leq 8$. The first non-zero $|\zeta_{1}|-|\zeta_{2}|$ happens at $m=9$ and has the following form, [...] A straightforward consequence of this theorem is that [...] Thus, for equally predictive features, the ReLU networks are always biased toward the more available feature.
```

> [!notation]
> - $\zeta$ — the sensitivity of the prediction to the amplification of a feature: the source's $\zeta_{1}$ and $\zeta_{2}$; this note writes them $\zeta_{\mathrm{s}}$ and $\zeta_{\mathrm{c}}$, as in [[A linear network's sensitivity gap to feature availability is zero at every order]].
> - $\mathrm{A}$ — the diagonal matrix of the amplifications, and $\mathrm{m}$ the vector of the class-conditional means of the two features, both declared in [[Two latent Gaussian features with one amplified as a shortcut]].

## Proof

The source proves it in its Appendix H.2 (as Theorem 6 there): with the quadratic approximation of the ReLU kernel the kernel operator has two non-zero eigenvalues (its Theorem 2), the alignment is computed in closed form from them, and its derivatives with respect to the amplifications are evaluated at unit amplification; the first order at which the two sensitivities differ is nine, and the closed form follows.

## Remarks

- The theorem holds under the small-covariance asymptotic and the quadratic approximation of the ReLU kernel; the source checks in Appendix I that the trend of the predictions is unchanged with the actual ReLU kernel and a real covariance in simulation.
- The sign rule says when the bias is toward the more-available feature and when toward the less-available one; the boundary between the two regions is where $\mathrm{a}_s^2\,\mathrm{m}_s^2 = \mathrm{a}_c^2\,\mathrm{m}_c^2$, that is, where the two features have equal mean amplification.
- The theorem is about the kernel regime of two-layer fully connected networks; it is the theoretical counterpart of the empirical finding that [[Trained models prefer the more available feature over the more predictive one|trained models prefer the more available feature]], which reaches deeper networks and a ResNet-18.
- The source states the theorem twice, in its main text (Theorem 4) and in its Appendix H.2 (Theorem 6, with the proof); this note quotes the main-text statement.