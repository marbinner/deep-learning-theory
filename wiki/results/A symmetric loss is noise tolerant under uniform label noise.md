---
type: result
summary: A symmetric loss is noise tolerant under uniform label noise when the noise level is below one minus one over the number of classes, whatever the data distribution and the class of classifiers.
rigor: proved
kind: theorem
provenance: published
source: "[[ghosh2017robust]]"
locator: "Theorem 1 and Remark 1"
assumes: ["[[Symmetric loss function]]", "[[Uniform label noise]]"]
independent-of: [data, architecture, algorithm, initialization, regime]
shows: ["[[Noise tolerance of a loss function]]"]
about: ["[[Learning with noisy labels]]"]
review: draft
---

Let $\ell$ be a [[Symmetric loss function|symmetric loss]] over $C$ classes: the sum of its values over the classes is the same constant for every input and every classifier. Let each training label be replaced, independently of the others, by a label drawn uniformly from the other classes, with probability $\Delta < (C-1)/C$: [[Uniform label noise|uniform label noise]] at noise level $\Delta$. Then risk minimization under $\ell$ is [[Noise tolerance of a loss function|noise tolerant]]: a classifier that minimizes the $\ell$-risk under the noisy distribution has the same probability of misclassification on the clean data as a classifier that minimizes it under the clean distribution. The conclusion holds whatever the distribution of the inputs and clean labels and whatever the class of classifiers.

> [!notation]
> - $\Delta$ — the noise level: the probability that a training label is replaced by a label of another class.

```quote
In a multi-class classification problem, let loss function $L$ satisfy Eq 2.
Then $L$ is noise tolerant under symmetric or uniform label noise if $\eta<\frac{k-1}{k}$.

[...]

Remark 1 Theorem 1 shows that symmetric losses are robust to uniform label noise. This does not depend on the data distribution. The only condition is that noise rate is less than $\frac{k-1}{k}$ which is not restrictive.
```

## Proof

The source proves it in Proof 1. Under uniform noise the risk under the noisy labels is an affine function of the clean risk: it equals $\kappa\Delta/(C-1)$ plus $(1 - \Delta C/(C-1))$ times the clean risk, where $\kappa$ is the constant of the symmetric loss. The slope is positive when $\Delta < (C-1)/C$, so a classifier that minimizes the clean risk also minimizes the noisy one, and the two have the same misclassification probability.

## Remarks

- **The source's symbols.** The source writes the number of classes as `k` and the noise level as `\eta`; this note writes $C$ for the number of classes, as the wiki does elsewhere, and $\Delta$ for the noise level, because $\eta$ is the learning rate in the wiki.
- **What the theorem does not say.** It is about the minimizer of the risk over a class of classifiers, not about the parameters that a training algorithm reaches on a finite sample. Theorem 4 of the source adds that empirical risk minimization under a symmetric loss is consistent under uniform noise for a class of finite VC dimension.
- **Which losses are symmetric.** The mean absolute error is symmetric, and the categorical cross-entropy and the mean squared error are not (Section 3 of [[ghosh2017robust]]).
