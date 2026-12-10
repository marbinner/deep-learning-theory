---
type: result
summary: On CFQ, three encoder-decoder architectures reach more than 97 per cent on a random split and less than 20 per cent on splits whose compound divergence is maximal at a small atom divergence.
rigor: empirical
provenance: published
source: "[[keysers2020measuring]]"
locator: "Section 5.2, Table 4"
assumes: ["[[CFQ (dataset)]]"]
unreported: [initialization, objective, algorithm]
excludes: ["[[Compositional generalization (definition)]]"]
architectures: ["[[Transformers]]", "[[Recurrent networks]]"]
review: draft
---

On [[CFQ (dataset)]], three encoder-decoder architectures were trained on 40 per cent of the data and evaluated on splits built to have a large compound divergence and an atom divergence of at most 0.02. On a random split the LSTM with attention, the Transformer and the Universal Transformer reach 97.4, 98.5 and 98.0 per cent accuracy; on the maximum-compound-divergence splits they reach 14.9, 17.9 and 18.9 per cent, with 95 per cent confidence intervals of about one point. Across splits built with target compound divergences from zero to the maximum, the mean accuracy falls as the compound divergence rises, and the squared correlation between the two is between 0.81 and 0.88, against 0.11 to 0.22 for the ratios of input and output lengths. The same comparison on SCAN gives 99.9 to 100 per cent on a random split and 1.1 to 6.1 per cent on the maximum-compound-divergence splits. The finding is that these architectures do not generalize compositionally on these splits, and that the compound divergence of the split predicts how far they fall.

```quote
The mean accuracy on the MCD splits is below 20% for all architectures, which means that even a large train set (about 96k instances) with a similar distribution of atoms between train and test is not sufficient for these architectures to perform well on the test distribution.
```

## Method

The models are an LSTM with Bahdanau attention (two layers of 512 hidden units, dropout 0.4), a Transformer (two layers, 128 hidden units, 16 heads) and a Universal Transformer (six layers, 256 hidden units, four heads), trained for 35,000 steps with batch sizes of 2,048 or 4,096 and learning rates of 0.03, 0.08 and 0.14 (Appendix E). Each experiment is run five times and the mean accuracy is reported with a 95 per cent confidence interval (Section 5.1). The paper reports the number of steps, the batch size and the learning-rate schedule but not the optimizer by name, and it does not name the loss; the algorithm and the objective are therefore listed as unreported, and the initialization is not reported either. The splits are built by a greedy algorithm that keeps the atom divergence at or below 0.02 while raising the compound divergence (Section 4).

## Remarks

- The compound divergence is computed from the rule applications that generated each example, so the split needs a dataset generated from a known grammar; the paper's method is not available for data whose compositional structure is unknown (Section 2).
- The accuracies are for models trained from scratch on the task, not for pretrained language models, and the paper says so.
- The paper's reading, that the models capture surface structure and not compositional structure, comes from an error analysis of one split in which the most common error is the omission of a clause (Section 5.2).
