---
type: result
summary: With two class sizes and penalized cross-entropy on free features, the minority classes have identical mean predictions once the total sample size times the effective penalty reaches the square root of the minority class size.
rigor: proved
kind: corollary
provenance: published
source: "[[hong2024neural]]"
locator: "Corollary 4 and Section 5.5 in JMLR (Corollary 3.3 on arXiv)"
assumes: ["[[Two groups of classes with different sample counts]]", "[[Unconstrained last-layer features]]", "[[Feature dimension at least the number of classes]]", "[[Cross-entropy loss]]"]
independent-of: [initialization, algorithm, regime]
models: ["[[Unconstrained features model]]"]
review: draft
---

Take [[Two groups of classes with different sample counts|two class sizes]] in the [[Unconstrained features model|unconstrained features model]]. Minimize mean [[Cross-entropy loss|cross-entropy]] over the training examples, with a penalty equal to half the squared norm of each of the classifier, feature matrix and bias multiplied by its own positive coefficient. Write these coefficients as $\lambda_W,\lambda_H,\lambda_b$. Each feature column counts once in the squared Frobenius norm. The feature dimension is [[Feature dimension at least the number of classes|at least the number of classes]].

At a global optimum, average the score vectors before adding the bias over the training examples of each class. Keep the numbers of classes, the minority class size and $\lambda_Z=\sqrt{\lambda_W\lambda_H}$ fixed. The mean score vectors of all minority classes coincide whenever

$$\rho=\frac{n_{\mathrm A}}{n_{\mathrm B}}\ \geq\
\frac{1}{K_{\mathrm A}}\left(\frac{1}{\lambda_Z\sqrt{n_{\mathrm B}}}-K_{\mathrm B}\right).$$

```quote
$$r=\frac{n_{A}}{n_{B}}\geq\frac{1}{k_{A}}\left[\frac{1}{\lambda_{Z}\sqrt{n_{B}}}-k_{B}\right],$$

the mean prediction matrix on minority classes collapses to one vector.
```

> [!notation]
> - $Z$ — matrix of scores on the training set before adding the bias. Its nuclear norm has coefficient $\lambda_Z$ in the equivalent convex problem.

```figure
id: minority-mean-score-threshold
title: When do the minority classes have the same mean score vector?
about: There are five classes in each group. The curve gives the threshold penalty for a given ratio of class sizes. Where the chosen penalty is on or above the curve, the minority means coincide. With 100 examples per minority class and a penalty of 0.005, the two lines meet at a ratio of three.
x: majority to minority class size ratio | 1 .. 10
y: effective penalty | 0 .. 0.021
control: count | examples per minority class | 25, 100, 400 | 100
control: penalty | chosen penalty | 0.002, 0.005, 0.01, 0.015 | 0.005
series: threshold penalty | 1/(sqrt(count)*(5*x+5))
series: chosen penalty | penalty
```

## Proof

Section 5.5 of [[hong2024neural]] uses the condition $n\lambda_Z\geq\sqrt{n_{\mathrm B}}$ from Proposition 11. Substitute $n=n_{\mathrm B}(K_{\mathrm A}\rho+K_{\mathrm B})$ and divide by the positive factors to obtain the displayed bound.

## Remarks

For five classes of each size, $n_{\mathrm B}=100$ and $\lambda_Z=0.005$, the condition first holds at $n_{\mathrm A}=300$. The total sample size is then 2,000, so both sides of the condition in the proof equal ten.

Adding the same bias to every mean score preserves equality. The [[Minority classifiers collapse to a single vector when the imbalance ratio is large|layer-peeled result]] concerns equality of classifier rows in the limit under norm constraints. The two results concern different variables and different forms of regularization.
