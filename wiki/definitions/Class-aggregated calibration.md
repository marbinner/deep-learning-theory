---
type: definition
kind: property
summary: An ensemble is class-aggregated calibrated on a distribution when, at every confidence value, the fraction of the inputs whose ensemble confidence equals that value and for which that confidence is the true label equals the value itself.
source: "[[jiang2022assessing]]"
locator: "Definition 4.3, Eq. (5)"
uses: ["[[Ensemble of the runs of a stochastic learning algorithm]]", "[[Class-wise calibration of an ensemble]]"]
review: draft
---

Let $\tilde h$ be the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of a stochastic learning algorithm on a distribution $\mathcal{D}$, with $(X, Y)$ a draw from $\mathcal{D}$, and let $q \in [0, 1]$ be a confidence value. The ensemble is **class-aggregated calibrated** on $\mathcal{D}$ when for every $q$,

$$\frac{\sum_{y} \mathbb{P}\bigl(Y = y,\ \tilde h_y(X) = q\bigr)}{\sum_{y} \mathbb{P}\bigl(\tilde h_y(X) = q\bigr)} = q ,$$

the numerator counting the draws on which some label receives the confidence $q$ and is the true label, and the denominator counting the draws on which some label receives the confidence $q$. The two sums count an input once per label that receives the confidence $q$ at it.

> [!notation]
> - $q$ — a confidence value in $[0, 1]$: the probability the ensemble gives to a label at an input.

```quote
#### Definition 4.3 .

The ensemble $\tilde{h}$
satisfies class-aggregated calibration
on $\mathscr{D}$ if for each $q\in[0,1]$,

$\frac{\sum_{k=0}^{K-1}p(Y=k,\tilde{h}_{k}(X)=q)}{\sum_{k=0}^{K-1}p(\tilde{h}_{k}(X)=q)}=q.$

(5)
```

## Remarks

- The condition is the [[Class-wise calibration of an ensemble|class-wise calibration]] averaged over the labels: where class-wise calibration asks the equality for each label separately, class-aggregated calibration asks it for the aggregate over all labels at one confidence value. Class-wise calibration implies class-aggregated calibration, and the source's theorem that calibration implies the [[Generalization disagreement equality]] is stated for the weaker condition ([[jiang2022assessing]], Theorem B.1).
- The source reports that the aggregated notion holds more gracefully in practice than the class-wise one (its Section 4.1 and Appendix D.7), and that it is closest to the static calibration of Nixon et al. (2019) among the notions in the literature (its Appendix B.5); [[kirsch2022note]] shows it is equivalent to the adaptive and static calibration errors of that paper.
- The deviation from this condition is measured by the [[Class aggregated calibration error]], which bounds the gap between the expected test error and the expected disagreement rate ([[jiang2022assessing]], Theorem 4.2).