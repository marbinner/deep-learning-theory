---
type: definition
kind: quantity
aliases: [Generalization loss of a predictive distribution]
summary: The Kullback–Leibler divergence from the true conditional density of the label to the density that a predictor assigns, averaged over the inputs.
source: "[[murfet2023deep]]"
locator: "Section 5, Eq. (5.1)"
review: draft
---

Let the true distribution of the data be $\mathcal{D}$, with a conditional density of the label given the input, and let a predictor assign to the label of an input $x$ the conditional density $\hat q(y \mid x)$ that it computes from the training sample. The **generalization error** of the predictor is the Kullback–Leibler divergence from the truth to the predictor, averaged over the distribution of the inputs,

$$G(\hat q) = \mathbb{E}_{x \sim \mathcal{D}} \operatorname{KL}\bigl( \mathcal{D}(y \mid x) \,\Vert\, \hat q(y \mid x) \bigr) ,$$

and it is zero exactly when the predictor assigns the true density at almost every input. The **average generalization error** at sample size $n$ is $\mathbb{E}[G(\hat q)]$, where the expectation is over the training sample of $n$ examples.

```quote
The generalisation error of the predictor $\hat{q}_{n}(y|x)$ is

$$G(n):=KL(q(y|x)||\hat{q}_{n}(y|x))=\int\!\int q(y|x)\log\frac{q(y|x)}{\hat{q}_{n}(y|x)}q(x)\,dy\,dx.$$

(5.1)

To account for sampling variability, we will work with the average generalisation error, ${\E}_{n}G(n)$, where ${\E}_{n}$ denotes expectation over the dataset $\mathcal{D}_{n}$.
```

> [!notation]
> - $G(\hat q)$ — the generalization error of the predictor whose conditional density is $\hat q$.
> - $\hat q(y \mid x)$ — the conditional density of the label that the predictor assigns at the input $x$.

## Remarks

- The source writes the predictor's density as `\hat{q}_{n}(y|x)`, with the sample size in the subscript, and its error as `G(n)`; this note writes the predictor as $\hat q$ and its error as $G(\hat q)$, and says "at sample size $n$" where the expectation is taken.
- The quantity is the divergence and not the cross-entropy: the cross-entropy of the predictor is this divergence plus the entropy of the truth, which does not depend on the predictor. A source that writes the *loss* of the predictor adds that entropy, as [[watanabe2022recent]] does when it writes the generalization loss as the sum of a term at the truth and the coefficient over the sample size.
- The error of a predictor that assigns a single density, such as the density at the maximum likelihood estimate, is measured the same way; the difference between predictors is in how the density is chosen ([[murfet2023deep]], Section 5).
