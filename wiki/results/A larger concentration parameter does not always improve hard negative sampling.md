---
type: result
summary: On vision problems the source's own experiments show that a larger concentration parameter does not always give better representations, and that correcting only partially for false negatives is harmful when it is large.
rigor: empirical
provenance: published
source: "[[robinson2021contrastive]]"
locator: "Section 6.1, Figure 4"
unreported: [initialization, objective, algorithm, regime]
about: ["[[False negatives in contrastive learning]]"]
review: draft
---

On the vision problems of the source, taking a larger concentration parameter for the hard sampling distribution does not necessarily lead to better downstream representations, while with true positive pairs as anchors the downstream accuracy rises monotonically with it until it converges. The source reads the difference as the cost of correcting for false negatives only approximately: the positive distribution is approximated by a set of data transformations, so the conditioning on true negatives is partial, and a large concentration parameter prefers exactly the candidates closest to the anchor, many of which share its class when the correction is partial.

```quote
By setting $\beta$ to large values, one can focus on only the hardest samples in a training batch. But is this desirable? [...] This observation suggests an explanation for why bigger $\beta$ hurts performance in practice. Debiasing (conditioning on the event $\{h(x)\neq h(x^{-})\}$) using the true $p^{+}$ corrects for sampling $x^{-}$ with the same label as $x$. However, since in practice we approximate $p^{+}$ using a set of data transformations, we can only partially correct. This is harmful for large $\beta$ since this regime strongly prefers $x^{-}$ for which $f(x^{-})$ is close to $f(x)$, many of whom will have the same label as $x$ if not corrected for.
```

## Method

The source trains SimCLR on STL10 and CIFAR-100 with the hard sampling distribution at several values of the concentration parameter and reads the downstream accuracy of a linear classifier on the learned representation (Figure 4, left and middle). The comparison it draws is against the same training with true positive pairs taken from the labels, for the positive pairs but not for the negatives, where the accuracy increases with the concentration parameter monotonically until it converges. It also reports annealing the concentration parameter to $0$ throughout training, which makes the result less sensitive to the value it starts at.

## Remarks

- This is an observation on two datasets with one architecture and one training procedure, not a theorem: the source states it as an explanation of what its figures show, and its own theory of [[Hard negative sampling converges to the worst case over true negatives]] is about the population objective and not about this training.
- What the source does not report is the fraction of same-class negatives in the batch as a function of the concentration parameter, nor a class distribution: the measurement is of the accuracy against the concentration parameter, and the mechanism is inferred from it. The two are the quantities [[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]] bounds and [[Uniform latent class distribution]] fixes.
- The two effects the source separates are the hardness of the negatives and the correctness of the conditioning, but it offers this as an explanation, not as a measurement of two separable effects: the monotone green curve of the true-positive comparison is what the source's "suggests an explanation" rests on, and "the hardness helps once the false negatives are removed" is the wiki's reading of it.
- The source's Figure 4 right reports that on STL10, in this case, hard sampling with debiasing obtains the highest linear readout accuracy and that either alone yields similar accuracy, all above the SimCLR baseline (its own caption: "Best results come from using both simultaneously"); that is a second measurement of the same trade-off.
- Nothing here says what a negative should be replaced by; [[The debiased contrastive loss bounds the supervised loss of the mean classifier]] is the other paper's answer to that question, and it is about the objective rather than the sampling.
