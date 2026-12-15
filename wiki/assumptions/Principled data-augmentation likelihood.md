---
type: assumption
summary: The likelihood of an input averages the network's predicted probabilities or logits over the augmentation distribution, and an augmented copy is not counted as an independent training example.
axis: objective
source: "[[nabarro2022data]]"
locator: "Section 3.2, Equations (11) to (14)"
review: draft
---

The likelihood of an example is built by averaging the network's predicted probability for its label, or averaged logits, over the distribution of augmented inputs, rather than replacing the input by one random augmentation or treating each augmented copy as an independent datapoint. The log-likelihood is intractable in general and is bounded below by the log of a sample average of probabilities or logits; in a finite orbit with a fixed set of augmentations it is computed exactly.

```quote
The exact but intractable log-likelihoods, for averaging logits and averaging probabilities are

$\displaystyle\mathcal{L}_{\text{prob}}^{i}\left(y_{i};\mathbf{w}\right)$
$\displaystyle=\log\P_{\text{prob}}\left(y_{i}\middle|\mathbf{x}_{i},\mathbf{w}\right)$

$\displaystyle=\log\E\left[\softmax_{y_{i}}\mathbf{f}(\mathbf{x}^{\prime}_{i};\mathbf{w})\right],$

(11)

$\displaystyle\mathcal{L}_{\text{logits}}^{i}\left(y_{i};\mathbf{w}\right)$
$\displaystyle=\log\P_{\text{logits}}\left(y_{i}\middle|\mathbf{x}_{i},\mathbf{w}\right)$

$\displaystyle=\log\softmax_{y_{i}}\E\left[\mathbf{f}(\mathbf{x}^{\prime}_{i};\mathbf{w})\right].$

(12)

We can form lower bounds on these quantities using $K$-sample estimators analogous to those in Burda et al., (2015)

$\displaystyle\hat{\mathcal{L}}_{\text{prob},K}^{i}\left(y_{i};\mathbf{w}\right)$
$\displaystyle=\log\left[\tfrac{1}{K}{\textstyle\sum}_{k=1}^{K}\softmax_{y_{i}}\mathbf{f}(\mathbf{x}^{\prime}_{i;k};\mathbf{w})\right],$

(13)

$\displaystyle\hat{\mathcal{L}}_{\text{logits},K}^{i}\left(y_{i};\mathbf{w}\right)$
$\displaystyle=\log\softmax_{y_{i}}\left[\tfrac{1}{K}{\textstyle\sum}_{k=1}^{K}\mathbf{f}(\mathbf{x}^{\prime}_{i;k};\mathbf{w})\right].$
```

## Remarks

- The source writes the parameters and augmented inputs in bold; this note writes the parameters as $\theta$ and an augmented input as the second input $x'$.
- With a single sampled augmentation both bounds collapse to the standard log-probability of a single random augmentation, which is the perturbed likelihood the construction is meant to replace.
