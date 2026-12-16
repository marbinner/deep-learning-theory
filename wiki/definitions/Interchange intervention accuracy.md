---
type: definition
kind: quantity
summary: The proportion of interchange interventions on which a low-level model and a high-level model agree on the output after the aligned intervention.
source: "[[geiger2025causal]]"
locator: "Definition 53"
review: draft
---

The **interchange intervention accuracy** of an alignment between a high-level causal model and a low-level causal model is the proportion of interchange interventions, drawn from a distribution over the interventions that the alignment allows, on which the two models agree on the output. The low-level model is intervened on and its output is translated by $\tau$; the high-level model is given the image of the same intervention; the two outputs are compared. A value of one says that the high-level model is an exact abstraction of the low-level one on the interventions drawn.

```quote
Consider a low-level causal model $\mathcal{L}$ aligned to a high-level causal model $\mathcal{H}$, an alignment $(\Pi,\pi)$ as defined in Definition 52, and a probability distribution $\mathbb{P}$ over the domain of $\omega^{\pi}$. We define the interchange intervention accuracy as follows:

$$\mathsf{IIA}(\mathcal{H},\mathcal{L},(\Pi,\pi))=\mathbb{E}_{\mathbf{i}\sim\mathbb{P}(\mathsf{Domain}(\omega^{\pi}))}\Big[\mathbbm{1}[\mathsf{Proj}_{\mathbf{X}^{\mathbf{Out}}_{\mathcal{H}}}(\tau^{\pi}(\mathcal{L}_{\mathbf{i}}))=\mathsf{Proj}_{\mathbf{X}^{\mathbf{Out}}_{\mathcal{H}}}(\mathcal{H}_{\omega^{\pi}(\mathbf{i})})]\Big].$$

Interchange intervention accuracy is equivalent to input-output accuracy if we further restrict $\omega$ to be defined only on interchange interventions where base and sources are all the same single input.
```

> [!notation]
> - $\tau$ — the translation from settings of the low-level model to settings of the high-level one.

## Remarks

- The quantity is a special case of the approximate transformation of [[geiger2025causal]] (Section 2.4), with the agreement of the outputs as the similarity and the expectation as the statistic; the source says so directly after the definition.
- The distribution over interventions is part of the quantity: the accuracy is with respect to the interventions that are drawn, and the source leaves the choice of distribution to the analysis.
- The source writes the high-level and low-level models as $\mathcal{H}$ and $\mathcal{L}$ (calligraphic); this note names them in words, because $\mathcal{H}$ and $\mathcal{L}$ are the Hilbert space and the training objective of the wiki.
