---
type: assumption
summary: The training data are triples of an input, a label and a spurious attribute, and the groups are the combinations of the label with the value of the attribute; the group of every training point is known, the group at test time is not.
axis: [data, target]
source: "[[sagawa2020distributionally]]"
locator: "Section 2 and Section 2.1"
review: draft
---

Each data point $(x, y)$ has an input attribute $a(x) \in \mathcal{A}$ that is spuriously correlated with the label $y \in \mathcal{Y}$, and the groups are the $M = |\mathcal{A}| \times |\mathcal{Y}|$ combinations of one value of the attribute with one label, one group for each pair $(a, y)$. The training data comprise triples $(x, y, g)$, so the group of every training point is known, but the group is not observed at test time, so the model cannot use it directly. In the sources' benchmarks the attribute takes two values — image background for Waterbirds, gender for CelebA, presence of negation words for MultiNLI — so $M = 4$ or $6$; the supplemental CelebA experiment uses $64$ groups from five attributes. The correlation between $a$ and $y$ holds on most of the training data and not on all of it: the groups where it fails are the minority groups. The training distribution is a mixture of the group distributions, which is what the risk and the objective of the next section assume.

```quote
Concretely, we adopt the group DRO setting (Hu et al., 2018; Oren et al., 2019) where the training distribution $P$ is assumed to be a mixture of $m$ groups $P_{g}$ indexed by $\mathcal{G}=\{1,2,\ldots,m\}$. [...] We assume that we know which group each training point comes from—i.e., the training data comprises $(x,y,g)$ triplets—though we do not assume we observe $g$ at test time, so the model cannot use $g$ directly. [...] each data point $(x,y)$ has some input attribute $a(x)\in\mathcal{A}$ that is spuriously correlated with the label $y$, and we use this prior knowledge to form $m=|\mathcal{A}|\times|\mathcal{Y}|$ groups, one for each value of $(a,y)$.
```

> [!notation]
> - $a$ — the spurious attribute of a data point: a feature of the input that predicts the label on most of the training data only.
> - $\mathcal{A}$ — the set of values the spurious attribute takes.
> - $\mathcal{G}$ — the set of groups: one group for each pair (value of the attribute, label).
> - $g$ — one group, $g \in \mathcal{G}$; its part of the data distribution is written `P_g` in the source's notation.
> - $M$ — the number of groups, $M = |\mathcal{A}| \times |\mathcal{Y}|$.
> - $P$ — the training distribution: the mixture of the group distributions the model is trained on.

## Remarks

- The condition says what the groups are, not how strong the correlation is: on Waterbirds $95\%$ of the waterbirds are placed against a water background and $5\%$ against land, and similarly for the landbirds ([[sagawa2020distributionally]], Appendix C.1), while the XOR assumption of this wiki states the strength by a parameter.
- [[liu2021just]] states the same groups for its benchmarks, as $(a, y) \in \mathcal{G} = \mathcal{A} \times \mathcal{Y}$, and [[lu2022importance]] as $g = (y, a) \in \mathcal{Y} \times \mathcal{A}$; on CivilComments-WILDS the groups of the evaluation overlap, sixteen of them for eight identities, which group DRO is not designed for ([[liu2021just]], Section 5.1).
- The group need not coincide with the label: label shift is the special case in which the groups are the classes ([[lu2022importance]], Remark 1).