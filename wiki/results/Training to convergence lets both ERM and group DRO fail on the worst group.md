---
type: result
summary: "Trained to convergence under default regularization, both ERM and group DRO fit the training data almost perfectly on Waterbirds, CelebA and MultiNLI, yet both attain high average but poor worst-group test accuracy."
rigor: empirical
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Section 3.1 and Table 1"
assumes: ["[[Groups given by label and spurious attribute]]", "[[Training to convergence with default regularization]]"]
unreported: [initialization]
models: []
architectures: []
shows: []
quantity: ["[[Worst-group risk]]"]
review: draft
---

Fine-tune a [[ResNet-50]] on Waterbirds and CelebA and a [[BERT]] on MultiNLI, with the groups of [[Groups given by label and spurious attribute]], by [[Empirical risk minimization]] and by the [[Group distributionally robust optimization objective]], to convergence under default regularization as in [[Training to convergence with default regularization]]. Both objectives then attain near-perfect worst-group training accuracy — at least $99.9\%$ under ERM, and near-perfect under group DRO, whose worst-group training accuracy the source does not separately quantify — and high average test accuracy ($97.3\%$, $94.8\%$ and $82.5\%$ for ERM on the three datasets), but poor worst-group test accuracy: $60.0\%$, $41.1\%$ and $65.7\%$ for ERM, and group DRO performs similarly, with no improvement on the worst group. The gap between average and worst-group test accuracy arises not from the worst-group training performance, which is near-perfect, but from the generalization gap being large on the worst group while small on average.

```quote
However, they perform poorly on the worst-case group at test time with worst-group accuracies of $60.0\%$, $41.1\%$, and $65.7\%$ respectively (Table 1, Figure 2). [...] Indeed, we find that group DRO models perform similarly to ERM models, attaining near-perfect training accuracies and high average test accuracies, but poor worst-group test accuracies (Table 1, Figure 2).
```

## Method

The source fine-tunes the standard models for each task with (minibatch) stochastic gradient descent for ERM and with the online algorithm of its Section 5 for group DRO, tunes the learning rate for ERM and uses the same setting for DRO, and measures the average accuracy over training and test sets drawn from the same distribution and the worst-group accuracy on the worst-performing group (Section 3). Training to convergence is the widespread practice for image models; for the language model it verified that training to convergence gave equally high average test accuracy (Section 3.1, footnote 2).

## Remarks

- The result is about the regime, not the optimizer: any model that fits the training data perfectly is near-optimal for both objectives, so the worst-case training loss carries no information about the worst-case test loss, and the failure is a generalization failure on the small groups.
- The numbers are for the three benchmarks of [[sagawa2020distributionally]] with their default hyperparameters; the source does not report a sweep over model sizes here, and the interaction with overparameterization is what its companion study measures.
- [[lu2022importance]] reports the same ERM numbers on the same benchmarks (Table 2 of its Section 4), and [[liu2021just]] reports ERM worst-group accuracies of $72.6\%$, $47.2\%$, $67.9\%$ and $57.4\%$ on Waterbirds, CelebA, MultiNLI and CivilComments-WILDS under its own tuning for worst-group validation accuracy.