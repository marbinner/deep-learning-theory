---
type: definition
kind: property
summary: An unlearned model makes predictions indistinguishable from those of a model retrained from scratch on the retained data, within a tolerance.
aliases: [RE]
source: "[[yu2025impossibility]]"
locator: "Definition 2.1"
review: draft
---

An unlearning algorithm satisfies **retrain equivalence** at tolerance $\varepsilon > 0$ when, for a model trained on a training sample partitioned into a forget set and a retain set, the [[prediction distance]] between its output and the model retrained from scratch on the retain set satisfies

$$\mathrm{distance}(\theta_{\text{u}}, \theta_{\text{r}}) \le \varepsilon$$

on a test set.

> [!notation]
> - $\theta_{\text{u}}$ — the parameters of the unlearned model, the model whose loss on the forget set was increased.
> - $\theta_{\text{r}}$ — the parameters of the model retrained from scratch on the retain set.
> - $\varepsilon$ — the tolerance of [[Retrain equivalence]]: how close the unlearned model's predictions must be to the retrained model's.
> - $\mathrm{distance}$ — the [[prediction distance]] of two models on the test set.

```quote
Let $\theta_{u}$ be the outcome of an unlearning algorithm on forget set $D_{f}$, and $\theta_{r}$ be the model retrained from scratch on $D_{r}$. For some $\varepsilon>0$, Retrain Equivalence is satisfied when $d(\theta_{u},\,\theta_{r})\;\leq\;\varepsilon.$
```

## Remarks

- The source writes the two models with subscripts `u` and `r`, the forget and retain sets `D_f` and `D_r`, and the predictions `\mathrm{Pred}(\theta, x)`; this note writes them $\theta_{\text{u}}$ and $\theta_{\text{r}}$, and $f(x; \theta)$, and says in this remark where each stands.
- The source writes the prediction distance with the letter `d`, which this wiki reserves for the input dimension; the [[prediction distance]] note writes it $\mathrm{distance}(\theta, \theta')$ and declares the formula itself.
- Full retraining satisfies retrain equivalence by construction; the interest of the property is that an unlearning algorithm that never sees the retain set can satisfy it too, at a runtime independent of the size of the retain set.
- The property is about predictions, not parameters: two models can be far apart in weight space and close in prediction distance.
- [[Local unlearning on two training orders amplifies their difference exponentially]] shows that a [[Gradient ascent on the forget set|local]] rule cannot satisfy it for two training orders at once, which [[yu2025impossibility]] call an impossibility triangle with path-independence and locality.
