---
type: result
summary: "An ensemble can satisfy the generalization disagreement equality without being class-aggregated calibrated: a binary example has infinitely many non-calibrated configurations with the same expected disagreement and test error."
rigor: proved
kind: proposition
provenance: published
source: "[[jiang2022assessing]]"
locator: "Proposition B.1, Appendix B.4"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
about: ["[[Deep ensembles]]"]
uses: ["[[Generalization disagreement equality of a stochastic learning algorithm]]", "[[Class-aggregated calibration]]"]
review: draft
---

For a stochastic algorithm $\mathcal{A}$ to satisfy the [[Generalization disagreement equality of a stochastic learning algorithm|generalization disagreement equality]], it is not necessary that its [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] $\tilde h$ be [[Class-aggregated calibration|class-aggregated calibrated]]. The source's example: a binary ensemble that assigns probability $0.1$ or $0.2$ to class $0$, each with probability $0.5$, has expected disagreement $0.25$; the expected test error equals $0.25$ whenever $0.8\varepsilon_1 + 0.6\varepsilon_2 = 0.2$, where $\varepsilon_1$ and $\varepsilon_2$ are the true probabilities of class $0$ on the two confidence levels. The calibrated choice $\varepsilon_1 = 0.1$, $\varepsilon_2 = 0.2$ is one solution of this equation; there are infinitely many others, such as $\varepsilon_1 = 0.25$, $\varepsilon_2 = 0$, at which the ensemble is not calibrated and the equality still holds.

```quote
#### Proposition B.1 .

For a stochastic algorithm ${\mathcal{A}}$ to satisfy GDE, it is not necessary that its corresponding ensemble $\tilde{h}$ satisfies class-aggregated calibration.
```

> [!notation]
> - $\varepsilon_1$ — the true probability that the label is class $0$ on the inputs where the ensemble gives class $0$ the confidence $0.1$.
> - $\varepsilon_2$ — the true probability that the label is class $0$ on the inputs where the ensemble gives class $0$ the confidence $0.2$.

```figure
id: disagreement-without-calibration
title: Disagreement can equal test error without calibration
about: In the binary example of Proposition B.1, the ensemble assigns class 0 a probability of 0.1 on half the inputs and 0.2 on the rest. The true fractions of class 0 are x in the first group (0 to 0.35) and s in the second (0 to 0.3). Expected test error is 0.15 + 0.4x + 0.3s. Expected disagreement stays at 0.25. With the slider at zero the lines meet at x = 0.25, although both groups are miscalibrated. Set the slider to 0.2 to see the calibrated crossing at x = 0.1.
x: class 0 frequency at score 0.1 | 0 .. 0.35
y: probability | 0.1 .. 0.4
control: s | Class 0 frequency at score 0.2 | 0 .. 0.3 step 0.01 | 0
series: expected test error | 0.15 + 0.4*x + 0.3*s
series: expected disagreement | 0.25
```

## Proof

The source proves it in Appendix B.4 by the example above: in the binary setting class-aggregated and class-wise calibration coincide, the expected disagreement of the example is $0.25$ by direct computation, and the expected test error is $0.15 + 0.5(0.8\varepsilon_1 + 0.6\varepsilon_2)$, which equals $0.25$ on the line $0.8\varepsilon_1 + 0.6\varepsilon_2 = 0.2$ — a one-parameter family of solutions, only one of which is the calibrated one.

## Remarks

- Calibration and the equality are not equivalent phenomena: calibration is one of infinitely many ways an ensemble can be configured to satisfy the equality ([[jiang2022assessing]], Appendix B.4).
- The example is a single binary ensemble, not a measurement on trained networks; it says what the theorems cannot exclude, not that uncalibrated ensembles occur in practice.