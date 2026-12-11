---
type: definition
kind: object
aliases: [Task vector (definition)]
summary: The difference between the weights of a model fine-tuned on one task and the weights of the same model before fine-tuning.
source: "[[ilharco2023editing]]"
locator: "Section 2"
about: ["[[Task arithmetic and model merging]]"]
review: draft
---

Let $\theta_{\mathrm{pre}}$ be the weights of a pretrained model and $\theta_{\mathrm{ft}}$ the weights obtained by [[Fine-tuning (definition)|fine-tuning]] it on a task, a dataset and a loss function. The **task vector** of that task is the element-wise difference between them,

$$\tau = \theta_{\mathrm{ft}} - \theta_{\mathrm{pre}},$$

a vector of the same space as the weights. Adding it to any model of the same architecture, with an optional scaling $s$, gives the weights $\theta + s \tau$; with $s = 1$ and the pretrained model itself, the result is the fine-tuned model.

> [!notation]
> - $\tau$ — a task vector: the difference between the fine-tuned weights and the pretrained weights.
> - $s$ — the scaling term applied to a task vector; the source writes `$\lambda$` for it.

```quote
The task vector $\tau_{t}\in\mathbb{R}^{d}$ is given by the element-wise difference between $\theta_{\textrm{ft}}^{t}$ and $\theta_{\textrm{pre}}$, i.e., $\tau_{t}=\theta_{\textrm{ft}}^{t}-\theta_{\textrm{pre}}$. [...] Task vectors can be applied to any model parameters $\theta$ from the same architecture, via element-wise addition, with an optional scaling term $\lambda$, such that the resulting model has weights $\theta_{\textrm{new}}=\theta+\lambda\tau$.
```

## Remarks

- The source indexes the task vector by its task, $\tau_t$, and writes the pretrained and fine-tuned weights as `$\theta_{\textrm{pre}}$` and `$\theta_{\textrm{ft}}^{t}$`; [[zhou2025vectors]] write the epoch of fine-tuning as a superscript, $\tau_t^{(k)}$. The operations built from task vectors — negation, addition and analogy — are named in [[Task arithmetic (definition)]].
- This is not the sense of "task vector" in the [[Fine-tuning theory]] literature: [[Well-conditioned source task vectors]] and [[Isotropic target task distribution]] speak of the vector of task coefficients in the representation of a source task, not of a weight difference.