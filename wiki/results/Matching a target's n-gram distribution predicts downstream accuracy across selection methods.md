---
type: result
summary: "For 8 selection methods from The Pile, a selected dataset's KL reduction in hashed n-gram features correlates with its average downstream F1 at Pearson $\rho = 0.82$; DSIR reaches the highest KL reduction and the best average F1."
rigor: empirical
provenance: published
source: "[[xie2023data]]"
locator: "Section 6 and Figure 3"
assumes: ["[[The Pile]]", "[[RoBERTa]]"]
architectures: ["[[Transformers]]"]
unreported: ["initialization", "target", "objective", "algorithm", "regime"]
about: ["[[Data pruning and scaling laws]]"]
review: draft
---

Across 8 data selection methods applied to [[The Pile]] — among them DSIR with hashed n-gram features, heuristic classification, random selection and expert (manual) curation — the average, over the 8 target feature distributions of the continued-pretraining setting, of the [[Kullback-Leibler divergence|KL divergence]] reduction from selection relative to random selection, measured in hashed n-gram features, is strongly correlated with the average downstream F1 of the model trained on the selected data: the Pearson correlation over the 8 methods is $\rho = 0.82$, and DSIR with hashed n-gram features achieves the highest KL reduction and the best average downstream F1 ([[xie2023data]], Section 6 and Figure 3). The KL reduction is computed from the features alone, without training a language model, which the source proposes as a cheap sanity check for data-selection methods. The correlation is across selection methods at one model size and one corpus, not across sizes, and it does not say that a higher KL reduction produces the higher F1.

```quote
We show that when computed on the hashed n-gram feature space, KL reduction of a selected dataset highly correlates with the downstream performance of a model trained on that data.
[...]
The average downstream F1 score is highly correlated with the KL reduction (Pearson $r$ = 0.82).
[...]
DSIR with hashed n-gram features achieves the highest KL reduction and the best average downstream F1.
```

The caption of Figure 3 gives the two axes: "Plot of average KL reduction on the n-gram feature space, defined as how much the selected dataset reduces KL divergence to the target distribution over just random sampling from The Pile, against average downstream F1 score over the 8 continued pretraining datasets in Table 1."

> [!notation]
> - $\rho$ — the Pearson correlation of the KL reduction of a selected dataset with its average downstream F1, over the 8 selection methods of Figure 3; the source writes it `r`.

## Method

In the continued-pretraining setting of Section 5, the selection methods that select from The Pile each build a pretraining subset for one target; heuristic classification and DSIR are the two the source says create a different pretraining dataset for every downstream dataset, while manual curation does not select at all but fine-tunes from the domain-adaptive pretraining checkpoints of Gururangan et al. (2020), whose data are domain-specific sources (Section 5). A RoBERTa-base model is continued-pretrained on the selected data and fine-tuned on each of the 8 downstream datasets, and Table 1 gives the per-dataset F1 and the average over the 8 datasets. The KL reduction of a selected subset is the average, over the 8 target feature distributions of Section 5, of the reduction in KL divergence relative to random selection in hashed n-gram features (Section 6, Eq. (2)); the feature distributions are estimated from 100k samples of each dataset. Figure 3 plots these averages against each other for the 8 methods.

## Remarks

- The correlation is a property of 8 points on a plane, at one model size, one corpus and one feature space: it ranks selection methods against each other and says nothing about how the F1 would scale with the number of selected examples or with the model size.
- KL reduction is computed from the features alone and is cheap. The source proposes it as a sanity check for future data-selection methods (Section 6); the correlation is a property of the 8 methods of Figure 3 and does not say that a higher KL reduction produces a higher F1.
- The source itself notes that the n-gram features capture word-level overlap and that a neural feature space may capture more (Section 9), so the feature space in which the KL reduction is measured is part of what the correlation says.