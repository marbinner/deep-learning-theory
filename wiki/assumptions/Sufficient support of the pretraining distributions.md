---
type: assumption
summary: The distributions over query states, in-context datasets and state histories have sufficient support for all conditional probabilities of the pretraining distribution to be well defined.
axis: data
source: "[[lee2023supervised]]"
locator: "Section 6.1"
review: draft
---

In the history-dependent pretraining of a [[Decision-pretrained transformer]], the distribution over query states $\mathcal{D}_{\mathrm{query}}$, the conditional distribution over in-context datasets $\mathcal{D}_{\mathrm{pre}}$ and the distribution over state histories $\mathfrak{S}$ have sufficient support that all conditional probabilities of the joint pretraining distribution are well defined.

```quote
We now make several assumptions to simplify the analysis. First, assume $\mathcal{D}_{\text{query}}$, $\mathcal{D}_{\text{pre}}$, and ${\mathfrak{S}}$ have sufficient support such that all conditional probabilities of $P_{pre}$ are well defined.
```

> [!notation]
> - $\mathcal{D}_{\mathrm{query}}$ — the distribution over query states; the source writes it `\mathcal{D}_{\text{query}}`.
> - $\mathcal{D}_{\mathrm{pre}}$ — the distribution over in-context datasets given the task; the source writes it `\mathcal{D}_{\text{pre}}`.
> - $\mathfrak{S}$ — the distribution over the state sequences in the history-dependent pretraining modification; the source writes it `{\mathfrak{S}}`.

## Remarks

- The source states this support condition before Assumption 1 in Section 6.1, alongside the assumption that the learned model matches the pretraining conditional distribution.
- The condition concerns the joint pretraining distribution in the history-dependent modification of pretraining; the in-context dataset distribution is also required to be compliant, stated separately as [[Compliant in-context dataset]].
