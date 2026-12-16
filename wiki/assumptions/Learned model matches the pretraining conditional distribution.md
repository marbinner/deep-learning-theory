---
type: assumption
summary: The pretrained transformer represents the pretraining conditional distribution of the optimal action exactly for every query state, dataset and history.
axis: algorithm
source: "[[lee2023supervised]]"
locator: "Assumption 1"
review: draft
---

Let $M_\theta$ be the pretrained model and $P_{\mathrm{pre}}$ the pretraining distribution. For all query states $s_{\mathrm{query}}$, in-context datasets $D$ and state-action histories $\xi_k$, the model's conditional distribution over actions equals the conditional distribution of the pretraining distribution:

$$P_{\mathrm{pre}}(a\mid s_{\mathrm{query}},D,\xi_k) = M_\theta(a\mid s_{\mathrm{query}},D,\xi_k) \qquad\text{for all } a\in\mathcal{A}.$$

The condition fixes the algorithm's output distribution, not how its parameters were found: it treats the pretrained model as fitting the pretraining distribution exactly, with enough coverage and data.

```quote
#### Assumption 1 .

(Learned model is consistent). Let $M_{\theta}$ denote the pretrained model. For all $(s_{\text{query}},D,\xi_{h})$,
we have $P_{pre}(a|s_{\text{query}},D,\xi_{h})=M_{\theta}(a|s_{\text{query}},D,\xi_{h})$ for all $a\in\mathcal{A}$.
```

> [!notation]
> - $M_\theta$ — the pretrained model with parameters $\theta$.
> - $P_{\mathrm{pre}}$ — the pretraining distribution, in the source written `P_{pre}`.
> - $s_{\mathrm{query}}$ — a query state.
> - $D$ — an in-context dataset of transitions.
> - $\xi_k$ — a history of $k$ states and optimal actions used by the history-dependent pretraining modification, in the source written `\xi_{h}`.
> - $a$ — an action in the action space $\mathcal{A}$.
> - $\mathcal{A}$ — the action space.

## Remarks

- The source notes that if $M_\theta$ is the global minimizer of the pretraining objective (2), then its expected squared distance from $P_{\mathrm{pre}}$ vanishes as the number of pretraining samples grows, for transformer model classes of bounded complexity.
- The assumption is about the pretrained model's conditional distribution; it does not restrict the architecture, initialization or optimizer that produced it.
- It is similar in role to [[The in-context predictor is the pretraining distribution conditioned on the prompt]], which assumes exact fit of a language model's pretraining distribution; the two are stated for different settings and different objects (a distribution over optimal actions versus a most-likely next token).
