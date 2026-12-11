---
type: definition
kind: object
family: loss
aliases: [FL, focal]
summary: The classification loss that multiplies the cross-entropy by a factor that decays to zero as the model's estimated probability of the true class grows, down-weighting examples already classified well.
axis: objective
source: "[[lin2017focal]]"
locator: "Section 3.2, Equation 4"
task: classification
proper-scoring-rule:
review: draft
---

For a binary classification task, let $y \in \{0, 1\}$ be the label of an example and $q \in [0,1]$ the model's estimated probability that its label is $1$, and write $p_{\textrm{t}} = q$ when $y=1$ and $p_{\textrm{t}} = 1-q$ when $y=0$: the model's estimated probability for the class of the label. The **focal loss** multiplies the [[Cross-entropy loss]] of the example by a factor that decays as $p_{\textrm{t}}$ grows toward $1$:

$$\ell_{\mathrm{FL}}(p_{\textrm{t}}) = -(1 - p_{\textrm{t}})^{\gamma} \log(p_{\textrm{t}}),$$

with a focusing parameter $\gamma \geq 0$. At $\gamma = 0$ the loss is the cross-entropy $-\log(p_{\textrm{t}})$; as $\gamma$ grows, the loss of an example the model already classifies well ($p_{\textrm{t}}$ near $1$) is multiplied by a factor near $0$ and down-weighted, while the loss of a misclassified example ($p_{\textrm{t}}$ small, factor near $1$) is nearly unchanged. The source uses the $\alpha$-balanced variant, which additionally weights the two classes:

$$\ell_{\mathrm{FL}}(p_{\textrm{t}}) = -\alpha_{\textrm{t}} (1 - p_{\textrm{t}})^{\gamma} \log(p_{\textrm{t}}), \qquad \alpha_{\textrm{t}} = \begin{cases} \alpha & \text{if } y = 1,\\ 1 - \alpha & \text{if } y = 0,\end{cases}$$

with $\alpha \in [0,1]$ the weight of class $1$.

```quote
More formally, we propose to add a modulating factor $(1-p_{\textrm{t}})^{\gamma}$ to the cross entropy loss, with tunable focusing parameter $\gamma\geq 0$. We define the focal loss as: $$\textrm{FL}(p_{\textrm{t}})=-(1-p_{\textrm{t}})^{\gamma}\log(p_{\textrm{t}}).$$ [...] In practice we use an $\alpha$-balanced variant of the focal loss: $$\textrm{FL}(p_{\textrm{t}})=-\alpha_{\textrm{t}}(1-p_{\textrm{t}})^{\gamma}\log(p_{\textrm{t}}).$$
```

> [!notation]
> - $q$ — the model's estimated probability that the label of an example is $1$.
> - $p_{\textrm{t}}$ — the model's estimated probability for the class of the label: $q$ when $y=1$ and $1-q$ when $y=0$.
> - $\alpha$ — the weight the $\alpha$-balanced variant of the focal loss gives to class $1$; $1-\alpha$ is the weight of class $0$.
> - $\gamma$ — the focusing parameter of the focal loss: how strongly the loss of well-classified examples is down-weighted.
> - $\ell_{\mathrm{FL}}$ — the focal loss on one example, as a function of $p_{\textrm{t}}$.

## Remarks

- The source writes the loss as $\textrm{FL}(p_{\textrm{t}})$ and its labels as `y\in\{\pm 1\}`; this wiki writes $\ell_{\mathrm{FL}}$ and $y \in \{0, 1\}$.
- The source states the loss for binary classification and says the extension to the multi-class case is straightforward, without writing it out; this note follows the binary form. The loss of one example is a function of the estimated probability of the true class alone, so the definition says nothing about how $p_{\textrm{t}}$ is produced.
- The source's experiments use $\gamma = 2$ with $\alpha = 0.25$, and report that RetinaNet is relatively robust to $\gamma \in [0.5, 5]$; these are settings of those experiments, not part of the definition. The appendix shows that the exact form is not crucial: an instantiation that rescales and shifts the input of the logarithm by the focusing parameter and a second parameter works nearly as well (Appendix A, Equation 8).
