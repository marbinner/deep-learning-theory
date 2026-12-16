---
type: result
summary: "Just Train Twice's error set contains worst-group examples 2.2x to 15.9x more often than they occur in the training data, with recall from 67.1% to 96.9%, which is why upweighting it improves worst-group accuracy."
rigor: empirical
provenance: published
source: "[[liu2021just]]"
locator: "Section 5.3 and Tables 2-5"
assumes: ["[[Groups given by label and spurious attribute]]"]
unreported: [initialization, objective]
models: []
architectures: []
shows: []
quantity: []
review: draft
---

Train the JTT identification model — [[Empirical risk minimization]] early-stopped at $T$ epochs — and take its error set $E$ of misclassified training examples, on Waterbirds, CelebA, MultiNLI and CivilComments with the groups of [[Groups given by label and spurious attribute]]. The worst group, defined as the group on which the ERM model tuned for worst-group validation accuracy has the lowest test accuracy, is strongly enriched in $E$: its examples appear in the error set $2.2$x to $15.9$x more frequently than in the training data across the four datasets, and the error set captures $67.1\%$ to $96.9\%$ of them, averaging $86.4\%$ recall ([[liu2021just]], Section 5.3, Tables 2–5). The enrichment roughly inversely tracks the ERM test accuracy of each group, so the error set also covers the other groups ERM does poorly on; the group composition of the error set matters — removing the waterbirds-on-water examples from it drops JTT's worst-group accuracy by $6\%$ on Waterbirds — while the exact examples inside it do not, replacing each with another from the same group costing $0.7\%$.

```quote
As reported in Table 2, we observe that the error set contains worst-group examples at a much higher rate (precision) than they appear in the training dataset (empirical rate). Worst-group examples appear in the error set 2.2x to 15.9x more frequently in the error set than in the training data, across the 4 datasets. [...] Additionally, the error set has high worst-group recall, ranging from 67.1% to 96.9% and averaging to 86.4% across the 4 datasets. Together, these results indicate that the worst group is included in the error set at relatively high both precision and recall.
```

> [!notation]
> - $E$ — the error set of JTT: the training examples the identification model misclassifies.
> - $T$ — the number of epochs the identification model is trained for before the error set is taken.

## Method

The source measures, per dataset, the precision (the fraction of the error set in the worst group), the recall (the fraction of the worst group in the error set) and the empirical rate (the fraction of the training data in the worst group), for identification models trained $40$ to $60$ epochs on Waterbirds and $1$ to $2$ epochs on CelebA, MultiNLI and CivilComments, each tuned per dataset for worst-group validation accuracy (Section 5.3, Appendix B.4).

## Remarks

- The enrichment is the mechanism the source offers for why JTT works without group annotations: the early-stopped ERM model fits the easy spurious correlation and fails on the groups where it does not hold, so its errors concentrate on the worst group, and upweighting them recovers much of the group DRO gain.
- It is a measurement, not a guarantee: the source lists a theoretical understanding of when and why JTT works as future work (Section 6), and the enrichment depends on the identification model being early-stopped enough — worst-group accuracy peaks for $T$ between $40$ and $60$ epochs on Waterbirds and falls when $T$ is too small or too large (Section 5.4, Figure 3).
- [[labonte2026sgd]]'s analysis of the XOR model gives a related observation: its Phase I length is a lower bound on the number of iterations before the early-stopped checkpoint of Just Train Twice is saved, "otherwise, the misclassifications may not correlate well with the minority group" (its Section 6).