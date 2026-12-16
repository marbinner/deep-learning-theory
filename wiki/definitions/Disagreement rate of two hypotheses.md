---
type: definition
kind: quantity
aliases: [Dis, Disagreement error]
summary: The disagreement rate of two hypotheses is the probability, over a new draw from the data distribution, that the two predict different labels.
source: "[[jiang2022assessing]]"
locator: "Section 3, Eq. (1)"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
review: draft
---

Let $h$ and $h'$ be two hypotheses — two maps from an input to a label — and let $\mathcal{D}$ be the distribution of the data, with $(x, y)$ a draw from it. The **disagreement rate** of $h$ and $h'$ on $\mathcal{D}$ is the probability that the two predict different labels on a new draw from $\mathcal{D}$,

$$\texttt{Dis}_{\mathcal{D}}(h, h') = \mathbb{E}_{(x, y) \sim \mathcal{D}}\bigl[\mathbf{1}\{h(x) \neq h'(x)\}\bigr] ,$$

where $\mathbf{1}$ is the indicator of the event it names. The expectation is over the input only: the label plays no part, so the rate can be measured on unlabelled data. When $h$ and $h'$ are two independent runs of one stochastic learning algorithm, the rate is a random variable through the runs, and its expectation over them is the expected disagreement rate.

> [!notation]
> - $\texttt{Dis}_{\mathcal{D}}(h, h')$ — the disagreement rate of the hypotheses $h$ and $h'$ on the distribution $\mathcal{D}$: the probability that they predict different labels on a new draw from $\mathcal{D}$.

```quote
Next, we denote the test error and disagreement rate for hypotheses $h,h^{\prime}\sim\mathscr{H}_{\mathcal{A}}$ by:

$\displaystyle\texttt{TestErr}_{\mathscr{D}}(h)$
$\displaystyle\triangleq\mathbb{E}_{\mathscr{D}}\left[\mathbbm{1}[h(X)\neq Y]\right]$
and

$\displaystyle\texttt{Dis}_{\mathscr{D}}(h,h^{\prime})$
$\displaystyle\triangleq\mathbb{E}_{\mathscr{D}}\left[\mathbbm{1}[h(X)\neq h^{\prime}(X)]\right].$

(1)
```

## Remarks

- The test error of one hypothesis, $\texttt{TestErr}_{\mathcal{D}}(h) = \mathbb{E}_{(x,y) \sim \mathcal{D}}[\mathbf{1}\{h(x) \neq y\}]$, is the same kind of average against the true label rather than against the other hypothesis; the [[Classification error]] is the same quantity stated for a classifier in general. Measuring the disagreement rate needs no labels, which is what makes the equality of the [[Generalization disagreement equality]] useful as an estimate.
- For any two hypotheses the disagreement rate lies between $0$ and twice the larger of the two test errors, by the triangle inequality; the equality says that in the settings it was measured in, the rate sits near the test error itself, not merely within those bounds ([[jiang2022assessing]], Section 1).
- In an experiment the rate is measured as the fraction of a test set on which the one-hot predictions of the two models differ ([[jiang2022assessing]], Section 3); the expectation over $\mathcal{D}$ is replaced by the empirical fraction on the test set.