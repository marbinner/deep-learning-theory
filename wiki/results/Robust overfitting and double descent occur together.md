---
type: result
summary: On CIFAR-10, adversarially trained Wide ResNets show double descent in width, and the gap between the best and the final checkpoint remains at every width, so the two effects occur together.
rigor: empirical
provenance: published
source: "[[rice2020overfitting]]"
locator: "Section 3.3 and Figure 5"
shows: ["[[Robust overfitting (definition)]]", "[[Double descent]]"]
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
review: draft
---

On [[CIFAR-10]], a family of Wide ResNets with depth 28 and varying width factor is trained by [[adversarial training]] against a ten-step [[projected gradient descent adversary]] in an $\ell_\infty$ ball of radius 8/255. The robust test error of the final model traces a [[double descent]] curve in the width: it falls and then rises to a peak at a width factor of 5, which the source says is well before robust interpolation of the training data, and falls again for larger widths. At every width the final model has a higher robust test error than the best checkpoint of its own run, so [[Robust overfitting (definition)|robust overfitting]] is present at every width, and the source reports that the two effects occur at the same time because they respond to different changes: longer training degrades robust test performance at every width, while a larger width improves it despite the overfitting. The largest width the source trains, a width factor of 20, reaches 41.8% robust test error at its best checkpoint and 48.8% at the end of training.

```quote
We find that, while increasing either training time or architecture size can be viewed as increasing model complexity, these two approaches actually have separate effects; training for longer degrades the robust test set performance regardless of architecture size, while increasing the model architecture size still improves the robust test set performance despite robust overfitting. [...] In Figure 5, we see that no matter how large the model architecture is, robust overfitting still results in a significant gap between the best and final robust test performance. However, we also see that adversarially robust training still produces the double descent generalization curve, as the robust test performance increases and then decreases again with architecture size, suggesting that the double descent and robust overfitting are separate phenomenon.
```

## Method

The hypothesis class is varied by the width factor of a Wide ResNet of depth 28, and the other training parameters are those of the source's CIFAR-10 experiments: stochastic gradient descent with batch size 128, weight decay $5 \cdot 10^{-4}$, and a learning rate of 0.1 divided by 10 at epochs 100 and 150. For each width the source plots the standard and robust test error of the best checkpoint and of the final model, where the final value is averaged over the last five epochs.

## Remarks

- The source says the double descent here occurs well before robust interpolation of the training data, at a width factor of 5, unlike the standard setting where the peak sits at the interpolation threshold.
- The statement reports that the two effects are separate as the source's reading of its curves ("suggesting"), not as a theorem.