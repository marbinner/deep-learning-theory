---
type: definition
kind: quantity
summary: "How much a model relies on the more available feature rather than the more predictive one, measured as the model's reliance over that of the Bayes-optimal classifier in a generative two-feature framework."
source: "[[herrmann2024foundations]]"
locator: "Section 3, Assessing shortcut bias"
review: draft
---

The **shortcut bias** of a model is how much more it relies on the shortcut feature than a statistically optimal classifier would: the reliance of the model on the shortcut feature, minus the reliance of the optimal classifier, both measured by the same probe-based score

$$\textit{bias} = \textit{reliance}_{\text{model}} - \textit{reliance}_{\text{optimal}},$$

where the reliance of a classifier $\mathcal{M}$ is the difference, over $q$ probe points drawn uniformly from the latent space, between the alignment of its predictions with the sign of the shortcut feature and its alignment with the sign of the core feature,

$$\textit{reliance}_{\mathcal{M}} = \frac{2}{q}\Big(\Big|\sum_{i}\hat{y}_{\mathcal{M}_i}\,\operatorname{sign}(z_{{\mathrm{s}}_i})\Big| - \Big|\sum_{i}\hat{y}_{\mathcal{M}_i}\,\operatorname{sign}(z_{{\mathrm{c}}_i})\Big|\Big).$$

Both quantities lie in $[-1, +1]$: a reliance of $+1$ means the model classifies every probe by the shortcut feature alone, $-1$ by the core feature alone, and $0$ if it treats the two alike. The optimal classifier is the [[Bayes-optimal estimator]] of the framework, found by linear discriminant analysis in its latent space; when the two features are correlated, $\sigma_{\mathrm{sc}} > 0$, some reliance on the shortcut feature is Bayes optimal, which is why the bias is measured relative to it and not against zero.

```quote
Assessing shortcut bias. Given a synthetic dataset and a model trained on this dataset, we assess the model's reliance on the shortcut feature, i.e., the extent to which the model uses this feature as a basis for classification decisions. [...] We perform this assessment in latent space, where the Bayes optimal classifier can be found by linear discriminant analysis (LDA) (see Figure 2 inset). The shortcut bias is the reliance of a model on the shortcut feature over that of the optimal, LDA: [...] where $n$ is the number of probe items. Both the reliance score and shortcut bias are in $[-1,+1]$.
```

> [!notation]
> - $z$ — the $i$-th latent feature of the generative framework of [[herrmann2024foundations]]; the subscript $\mathrm{s}$ names the feature that may be the shortcut and $\mathrm{c}$ the core feature.
> - $\textit{reliance}_{\mathcal{M}}$ — how strongly classifier $\mathcal{M}$ classifies probes by the shortcut feature rather than the core one: the difference of its alignment with $\operatorname{sign}(z_{\mathrm{s}})$ and with $\operatorname{sign}(z_{\mathrm{c}})$, scaled by $2/q$.
> - $\operatorname{sign}$ — the sign function: $+1$ for a positive feature value, $-1$ for a negative one.
> - $q$ — the number of probe points; the source writes $n$ for it, which this wiki reserves for the number of training examples, so the formula and the prose of this note read $q$.
> - $\mathcal{M}$ — the classifier whose reliance is measured: a trained network or the optimal classifier.
> - $\mathrm{s}$ — the shortcut: the label of the latent feature that may be the shortcut.
> - $\mathrm{c}$ — the core: the label of the latent feature that determines the class.

## Remarks

- The measure is defined for the generative framework of [[herrmann2024foundations]]: it probes the latent space of the framework, not the input, so it measures the model's decision rule, not its internals. The source justifies the measure in its Appendix C.1.
- It is a measure of the *amount* of shortcut reliance, not of which feature is the shortcut: the roles of the two features are fixed by the design of the dataset, where the more available feature is treated as the shortcut.
- [[A deeper and more nonlinear network over-relies on the more available feature]] and [[ResNet-18 prefers the object with the larger pixel footprint]] report this bias measured on models trained in the framework; [[A one-hidden-layer ReLU network is biased toward the more available feature]] proves a bias of the same direction in a one-hidden-layer ReLU network, through a different measure, the sensitivity of the kernel regression predictor to the amplification of each feature.