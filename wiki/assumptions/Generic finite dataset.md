---
type: assumption
summary: The training set is a finite dataset on which no distribution is assumed, and the conclusion of the result holds for almost all such datasets, in the sense of full Lebesgue measure.
axis: data
source: "[[karhadkar2024mildly]]"
locator: "Section 1, Lemma 1"
review: draft
---

The training set is a finite dataset $(X, y)$ of $n$ points in $\mathbb{R}^{d_0}$, with no assumption on the distribution it is drawn from. A property of the dataset holds for *generic* datasets when it holds for every dataset outside a proper algebraic subset of dataset space; such a property holds on a set of full Lebesgue measure, so the results that assume it hold for almost all datasets. The source states this in the comparison with Safran & Shamir (2018), for whom the data is drawn from a fixed distribution.

```quote
Unlike Safran & Shamir (2018), we do not assume any particular distribution on our datasets; our results hold for almost all datasets (a set of full Lebesgue measure).
```

> [!notation]
> - $d_0$ — the input dimension, as the source writes it; the wiki's registry uses $d$ for the input dimension, and this note keeps the source's $d_0$ because the source's own symbols distinguish the input dimension from the hidden widths $d_l$.

## Remarks

- The condition is on the data and not on the model: it says nothing about the network's width or its readout. It is the data condition of [[karhadkar2024mildly]]'s Theorems 5, 10, 12 and 13, each of which is stated for generic datasets.
- "Generic" here is the source's own term, defined by its Lemma 1: a property holds for generic datasets if it holds off a proper algebraic set, and then in particular on a set of full Lebesgue measure. This is weaker than a distributional assumption and stronger than a single fixed dataset.
- The condition does not require the dataset to be in general position; that is a separate condition the source states for its count of non-empty activation regions (Proposition 6).
