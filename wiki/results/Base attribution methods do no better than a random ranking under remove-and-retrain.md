---
type: result
summary: On ImageNet, Birdsnap and Food 101 with ResNet-50, gradients, integrated gradients and guided backpropagation rank features no better than a random ranking when the top-ranked pixels are removed and the model is retrained.
rigor: empirical
provenance: published
source: "[[hooker2019benchmark]]"
locator: "Section 4.3.2, Figure 4"
unreported: [initialization, objective, algorithm]
architectures: ["[[Convolutional networks]]"]
about: ["[[Attribution methods]]"]
review: draft
---

Rank the pixels of each image by a feature-importance estimate, replace the top fraction of them with the per-channel mean in both the training and the test set, retrain a ResNet-50 from random initialization, and measure the test accuracy. The source runs this on three image datasets — [[ImageNet]], Birdsnap and Food 101 — and the finding holds on all three: gradients, integrated gradients and guided backpropagation do no better than a random ranking at every fraction tried, from 10% to 90% of the pixels replaced, and fall further behind it as the fraction grows. The `assumes` list names only [[ImageNet]] because Birdsnap and Food 101 have no page in this wiki and are not planned by a hub; the result is not limited to ImageNet.

```quote
Surprisingly, the left inset of Fig. 4 shows that these estimators consistently perform worse than the random assignment of feature importance across all datasets and for all thresholds $t=[0.1,0.3,0.5,0.7,0.9]$. Furthermore, our estimators fall further behind the accuracy of random guess as a larger fraction $t$ of inputs is modified. The gap is widest when $t=0.9$.
```

## Method

The authors compute a feature-importance estimate for every image with each method, rank the pixels, and replace the highest-ranked fraction $t$ with the per-channel mean, for $t$ from 10% to 90%. They generate new training and test sets at each $t$, train five ResNet-50 models from random initialization on each, and report the mean test accuracy. The control is a random ranking of the same fraction, and a Sobel edge filter is a second control. The base estimators are gradients, integrated gradients and guided backpropagation; the paper also evaluates ensembles of noisy estimates.

## Remarks

- The random ranking is a lower bound, not a null hypothesis with a test: the paper reports that the base estimators are on par with or worse than it at all fractions and on all three datasets.
- The accuracy of the retrained model is not the accuracy of the model whose estimates were ranked; the paper discusses this and the case of redundant features in Section 3.
- The paper's positive result is about the ensembles: SmoothGrad-Squared and VarGrad far outperform the base methods and the random ranking, and the authors say that why they work is not understood.
