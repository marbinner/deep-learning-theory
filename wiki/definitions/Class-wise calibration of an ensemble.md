---
type: definition
kind: property
aliases: [Class-wise calibration]
summary: An ensemble is class-wise calibrated on a distribution when, for every confidence value and every class, the label equals that class with probability equal to the confidence on the inputs where the ensemble gives that class that confidence.
source: "[[jiang2022assessing]]"
locator: "Definition 4.2, Eq. (4)"
uses: ["[[Ensemble of the runs of a stochastic learning algorithm]]", "[[Calibration of a probabilistic classifier]]"]
review: draft
---

Let $\tilde h$ be the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of a stochastic learning algorithm on a distribution $\mathcal{D}$, so that $\tilde h_y(x)$ is the probability the ensemble gives the label $y$ at the input $x$, and let $(X, Y)$ be a draw from $\mathcal{D}$. The ensemble is **class-wise calibrated** on $\mathcal{D}$ when for every confidence value $q \in [0, 1]$ and every label $y$,

$$\mathbb{P}\bigl(Y = y \mid \tilde h_y(X) = q\bigr) = q ,$$

that is, among the inputs where the ensemble gives the label $y$ the confidence $q$, the fraction whose true label is $y$ is $q$ itself.

> [!notation]
> - $q$ — a confidence value in $[0, 1]$: the probability the ensemble gives to a label at an input.

```quote
#### Definition 4.2 .

The ensemble model $\tilde{h}$
satisfies class-wise calibration
on $\mathscr{D}$ if for any confidence value $q\in[0,1]$ and for any class $k\in[K]$,

$$p(Y=k\mid\tilde{h}_{k}(X)=q)=q.$$

(4)
```

## Remarks

- The condition is per label: the confidence that the ensemble gives to each label separately must match the frequency of that label. It is stronger than the [[Confidence calibration|confidence calibration]] of a single classifier, which constrains only the largest entry, and it is stronger than [[Calibration of a probabilistic classifier|calibration]] in the sense of the literature in what it conditions on: it groups inputs by the confidence of one label, not by the whole predicted distribution ([[jiang2022assessing]], Appendix B.5, relates it to the notions in the literature).
- The weaker [[Class-aggregated calibration]], which averages the condition over the labels weighted by the mass at each confidence, is what the theorems of [[jiang2022assessing]] need; class-wise calibration implies it, and the source proves the equality under the weaker condition (its Theorem B.1).
- The source reports that ensembles of SGD-trained networks nearly satisfy the condition on CIFAR-10 (its Section 5, Figures 6 to 8), and [[kirsch2022note]] reports that its class-wise variant of the calibration error grows as the disagreement of the ensemble grows.