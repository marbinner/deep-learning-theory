---
type: definition
kind: procedure
summary: The unlearning rule that steps the parameters up the loss on the forget set, using gradients computed on the forget set only.
aliases: [gradient ascent unlearning]
axis: algorithm
source: "[[yu2025impossibility]]"
locator: "Section 3 (forget set and local unlearning), with Definition 2.2"
review: draft
---

Let $S_U$ be a forget set of $k$ examples and let $\ell$ be the squared loss $\lVert f(x; \theta) - y \rVert^2$. **Gradient ascent on the forget set** with step size $\eta > 0$ is the rule that, from the trained parameters $\theta$, iterates

$$\theta_{t} = \theta_{t-1} + \eta \, \nabla_\theta \hat R_U(\theta_{t-1}), \qquad \hat R_U(\theta) = \frac{1}{k} \sum_{i=1}^{k} \ell(f(x_i; \theta), y_i),$$

moving the parameters uphill on the forget set rather than downhill, and returns $\theta_t$ for the chosen $t$. It uses gradient information computed on the forget set only.

> [!notation]
> - $U$ — the label of the forget set, as a subscript: $S_U$ is the forget set, $\hat R_U$ its average loss.


```quote
Each of $\theta_{AB}$ and $\theta_{BA}$ goes through gradient ascent unlearning on the squared loss over $S_{U}$. For unlearning step size $\eta>0$, the model update at step $t$ is given by $\theta_{t}=\;\theta_{t-1}+\eta\,\nabla_{\theta}\bigl(1/k\|X_{U}\theta_{t-1}-y_{U}\|_{2}^{2}\bigr).$
```

## Remarks

- The source's Definition 2.2 defines a **local** unlearning algorithm as one that requires gradient information computed on the forget set only; gradient ascent, Negative Preference Optimization and SimNPO are its examples. This note defines the gradient-ascent instance, the one the source's theory uses.
- Gradient ascent is a descent rule run in reverse: it maximizes the training loss on the forget set instead of minimizing it, so the forget set stops being fit, at the cost of changing the model everywhere the forget gradient points.
- The name "negative training" or "gradient ascent unlearning" is used in the literature for the same rule.
