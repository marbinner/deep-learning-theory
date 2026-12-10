---
type: assumption
aliases: [Disjoint augmentations]
summary: The augmentation distributions of different inputs have disjoint supports, so an augmented view reveals which input it came from.
axis: data
source: "[[saunshi2022understanding]]"
locator: "Definition 4.1"
review: draft
---

The augmentation distributions are **disjoint** when, for every two distinct inputs $x_1$ and $x_2$, the distribution of the augmented view of $x_1$ has support disjoint from that of the augmented view of $x_2$: an augmented view reveals which input it came from.

```quote
We say the augmentation distributions are disjoint if for all distinct inputs $\bar{x}_{1},\bar{x}_{2}\in\bar{{\mathcal{X}}}$, augmentation distributions ${\mathcal{A}}(\cdot\mid\bar{x}_{1})$ and ${\mathcal{A}}(\cdot\mid\bar{x}_{2})$ have disjoint supports.
```

> [!notation]
> - $\mathcal{A}(\cdot\mid x)$ — the distribution of the augmented view of the input $x$.

## Remarks

- The source measures how close an augmentation comes to disjoint by the accuracy of a classifier that recovers the input from an augmentation, and reports that standard image augmentations on CIFAR-10 are close to disjoint: over 99.5% accuracy in the input identification task (Section 5.2).
- A weaker condition is the source's approximate disjointness (Definition 4.2 of the source): the error of the best classifier that recovers the input from an augmentation is at most a small threshold, with disjointness the case of zero error.
- The condition is joint with the labeling only through the downstream task: it says what an augmentation reveals about the input, and the lower bounds of [[With disjoint augmentations a representation can have low contrastive loss and chance downstream accuracy]] add a balanced binary labeling on top of it.
- The source writes the inputs as `\bar{x}` and the augmentation distribution as `${\mathcal{A}}(\cdot\mid\bar{x})}`; this wiki writes the inputs $x$ and keeps the augmentation symbol.
