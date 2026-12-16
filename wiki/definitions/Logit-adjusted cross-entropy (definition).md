---
type: definition
kind: object
family: loss
aliases: [LA loss, logit adjusted softmax cross-entropy]
summary: The cross-entropy loss with a per-class offset added to the scores, the offset being a temperature times the log of the class frequency.
axis: objective
source: "[[menon2021longtail]]"
locator: "Section 5.1, Equation 10"
task: classification
proper-scoring-rule:
review: draft
---

For a $C$-class classification task with scores $\hat y \in \mathbb{R}^C$, class frequencies $\mathrm{f}_y$ estimated from the training labels, and a temperature $\tau > 0$, the **logit adjusted cross-entropy** adds to each score a per-class offset that is $\tau$ times the log of that class's frequency, and applies the [[Cross-entropy loss]] to the adjusted scores:

$$\ell_{\mathrm{LA}}(y, \hat y) = -\log \frac{\exp(\hat y_y + \tau \log \mathrm{f}_y)}{\sum_{k=1}^{C} \exp(\hat y_k + \tau \log \mathrm{f}_k)}.$$

For $\tau = 0$ it is the plain [[Cross-entropy loss]]. At a minimizer of its expected loss the scores are the log-posterior minus each class's log-frequency, which demands a larger margin between a rare positive class and a dominant negative class than plain cross-entropy does; Menon et al.'s theorem on its consistency for the balanced error is a note of its own, linked below. A classifier trained with plain cross-entropy can instead be corrected after training by subtracting $\tau \log \mathrm{f}_y$ from its scores, the **post-hoc logit adjustment** of [[menon2021longtail]]; the two coincide for convex objectives and may differ for a network trained with an optimizer that breaks the symmetry.

```quote
From §3, the second approach to optimising for the balanced error is to directly model $\mathbb{P}_{\mathrm{bal}}(y\mid x)\propto{\mathbb{P}(y\mid x)}/{\mathbb{P}(y)}$. To do so, consider the following logit adjusted softmax cross-entropy loss for $\tau>0$: [...] (10) Given a scorer that minimises the above, we now predict ${\operatorname{argmax}}_{y\in[L]}f_{y}(x)$ as usual.
```

> [!notation]
> - $\ell_{\mathrm{LA}}$ — the logit adjusted cross-entropy on one example with label $y$ and scores $\hat y$; the source writes it `$\ell(y,f(x))$`.
> - $\mathrm{f}_y$ — the frequency of class $y$ in the training labels, an estimate of the class prior; the source writes it `$\pi_{y}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.
> - $\tau$ — the temperature of the adjustment: how strongly the log-frequency offset enters the scores; the source writes it `$\tau$`.

## Remarks

- The source writes the scores `$f(x)$` and the number of classes `$L$`; this wiki writes them $\hat y$ and $C$, following [[Cross-entropy loss]], and writes the class frequency `$\pi_y$` as $\mathrm{f}_y$.
- The source states the loss for multiclass classification with one label $y$ per example, and says the post-hoc variant applies the same offset to a trained classifier; both are in its Sections 4 and 5.
- The loss is not proper scoring rule in the sense of predicting the native class-posterior $\mathbb{P}(y\mid x)$: its minimizer estimates the balanced posterior $\mathbb{P}^{\mathrm{bal}}(y\mid x)$ instead, so applying a further post-hoc adjustment on top of it is statistically incoherent (Section 5.3 of the source).
- The consistency theorem is [[The logit adjusted loss is Fisher consistent for the balanced error]].
