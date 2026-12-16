---
type: assumption
summary: There is a classifier that predicts the label of an original input from one of its augmented views with error at most α.
axis: target
source: "[[haochen2021provable]]"
locator: "Assumption 3.6"
review: draft
---

Let an augmented view $x'$ of an original input $x$ be drawn from $\mathcal{A}(\cdot\mid x)$, and let $y$ be the label of $x$. The labels are **recoverable from augmentations with error $\alpha$** if there is a classifier $g$ on augmented views such that

$$\mathbb{P}\left[g(x')\neq y\right]\leq\alpha$$

over original inputs and their augmented views. The source writes the original input as `\bar{x}` and its label as `y(\bar{x})`.

```quote
Let $\bar{x}\sim\mathcal{P}_{\overline{\mathcal{X}}}$ and $y(\bar{x})$ be its label. Let the augmentation $x\sim\mathcal{A}(\cdot|\bar{x})$. We assume that there exists a classifier $g$ that can predict $y(\bar{x})$ given $x$ with error at most $\alpha$. That is, $g(x)=y(\bar{x})$ with probability at least $1-\alpha$.
```

> [!notation]
> - $\mathcal{A}$ — the distribution of augmented views of an input; $\mathcal{A}(\cdot\mid x)$ is the distribution for input $x$.
> - $g$ — a classifier on augmented views.
> - $\alpha$ — the label-recovery error.

## Remarks

- This is the condition that lets an augmentation differ in class on some fraction of views: when $\alpha=0$ every augmentation determines the original label; $\alpha>0$ permits augmentations whose views are consistent only with a different class.
- The source explains that a small $\alpha$ means different classes have few shared augmentations in the augmentation graph, so the graph can be partitioned into clusters corresponding to classes with few edges across them (Section 3.3).
- It is related to [[Augmentation inconsistency]]: choosing $g$ to be the best augmentation-to-label predictor gives inconsistency at most $\alpha$, which is how [[saunshi2022understanding]] recovers this quantity in its function-class-dependent bound (Section 4.3).
- [[Label-invariant augmentation]] is a condition on the conditional label law of every augmented view; the present assumption allows the recovered label to be wrong on a fraction $\alpha$ of views.
