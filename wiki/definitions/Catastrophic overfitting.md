---
type: definition
kind: property
summary: A way for a learning rule to overfit in which the limiting expected risk grows without bound, so that interpolating the training data costs all of the signal.
source: "[[mallinar2022benign]]"
locator: "Section 2.2, Table 1"
review: draft
---

A learning rule that interpolates noisy training data **overfits catastrophically** if, as the sample size grows, its expected risk grows without bound: the interpolation costs more than any fixed amount of signal, and no larger training set repairs it. In the setting of [[Squared loss|squared loss]] the rule's expected risk has no finite limit; in classification the limit is the risk of guessing a label at random, the worst a classifier can do.

```quote
We shall categorize learning procedures in terms of their asymptotic expected risk. [...] As the number of samples $n\to\infty$, the sequence of expected risks $\{\mathcal{R}_{n}\}_{n}$ can behave in three different ways, as listed in Table 1. These three limiting behaviors define our taxonomy.
```

> [!notation]
> - $C$ — the number of classes of a balanced classification task: the risk of guessing a label at random is $1 - 1/C$, and that is the limit that makes overfitting catastrophic in classification.
> - $\mathcal{R}_n$ — the expected risk of the rule on $n$ training examples, averaged over the draw of the training set.

## Remarks

- The counterpart of this property is [[Benign overfitting]], in which the limiting risk is the smallest risk any rule attains, and [[Tempered overfitting]], in which it is finite but above that smallest risk. The three are the only possibilities for a rule whose expected risk has a limit, so a rule that interpolates noisy data is in exactly one of them.
- The source reads catastrophic overfitting as what classical statistical learning theory predicts of an interpolating rule, and gives rank-$n$ polynomial interpolation as an example: its training error is zero at every sample size while its test error grows without bound.
- In the kernel regression setting of [[A power-law kernel spectrum is tempered with a fixed excess]], the class is the one a spectrum that decays at least as fast as $i^{-\log i}$ gives; the Gaussian kernel is the familiar example, since its spectrum decays faster than any power law and its ridgeless fit is catastrophic.
- The source writes the number of classes as `K`; here it is $C$, because $K$ is the kernel in this wiki ([[Notation for data and models]]).