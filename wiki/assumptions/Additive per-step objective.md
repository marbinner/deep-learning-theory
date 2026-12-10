---
type: assumption
summary: The training objective is a sum of losses, one for each step of the sequence.
axis: objective
source: "[[pascanu2013difficulty]]"
locator: "Section 1.1"
uses: ["[[Recurrent network (definition)]]"]
review: draft
---

The training objective is a sum of per-step losses,

$$\mathcal{L} = \sum_{\tau} \mathcal{L}_\tau,$$

where $\mathcal{L}_\tau$ is the loss at step $\tau$ of the sequence and may depend on the state at that step and on the target there. The gradient with respect to the parameters is then a sum of per-step terms, and each term is a product of the Jacobians of the steps between the parameter and the step at which the loss is taken.

```quote
A cost $\mathcal{E}$ measures the performance of the network on some given task and it can be broken apart into individual costs for each step $\mathcal{E}=\sum_{1\leq t\leq T}\mathcal{E}_{t}$, where $\mathcal{E}_{t}=\mathcal{L}(\mathbf{x}_{t})$.
```

## Remarks

- The source writes the objective as `E` and the per-step loss as `E_t`; this note writes the objective as $\mathcal{L}$ and the per-step loss as $\mathcal{L}_\tau$, and uses $\tau$ for the step of the sequence.
- The assumption is about the form of the objective, not about which loss is used. A cross-entropy loss on a label at every step and a squared loss on a target at every step both have this form.
