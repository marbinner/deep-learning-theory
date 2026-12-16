---
type: assumption
summary: Each noisy label is drawn uniformly from all the classes, the correct one included, with the probability of the correct label set by the noise ratio.
axis: target
source: "[[rolnick2018robust]]"
locator: "Section 5"
review: draft
---

To every clean example the training set is diluted with $\alpha$ further examples whose labels are drawn uniformly at random from all $m$ classes, the correct one included: of the $1+\alpha$ labels attached to a clean example, the observed label is the correct one with probability $\frac{1}{1+\alpha}$ and any one class with probability $\frac{\alpha}{m(1+\alpha)}$, where $\alpha$ is the ratio of noisy labels to clean labels. The noisy label is drawn without regard to the input image itself: it may depend on the correct class but not on the image.

```quote
For a training set with noisy labels, we may consider the label $f(x)$ given in the training set to be merely an approximation to the true label $f_{0}(x)$. [...] Consider the case of $n$ training examples, and $\alpha n$ noisy labels that are sampled uniformly at random from the set $\{1, 2, \dots, m\}$. Then, $f(x) = f_{0}(x)$ with probability $\frac{1}{1+\alpha}$, and otherwise it is $1, 2, \dots, m$, each with probability $\frac{\alpha}{m(1+\alpha)}$.
```

> [!notation]
> - $\alpha$ — the ratio of noisy labels to clean labels in the diluted training set; the source writes it `$\alpha$`.

## Remarks

- The source writes the noise level this way in its analysis of the effective batch size (Section 5). Its `$f(x)$` is the label given in the training set and its `$f_0(x)$` the true label, which the wiki's `$f^\star$` names; the passage quoted above is that analysis. The sentence is in the prose, not in a numbered condition.
- The source states that the noisy label does not depend on the image itself (Section 3); the noisy copies are further draws of existing examples from the same dataset (Section 3.4).
- [[Uniform label noise]] is the related condition in which the replacement is drawn from the incorrect classes only; with $m$ classes the two agree when the probabilities are matched by $\frac{p}{m-1} = \frac{\alpha}{m(1+\alpha)}$, i.e. a noise level of $\frac{\alpha(m-1)}{m(1+\alpha)}$ here — a computation of this article, as neither source states the equivalence.
- The source evaluates on a test set that is free from noisy labels (Section 3.1).