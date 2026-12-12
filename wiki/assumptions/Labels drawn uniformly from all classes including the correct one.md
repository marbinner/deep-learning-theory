---
type: assumption
summary: Each noisy label is drawn uniformly from all the classes, the correct one included, with the probability of the correct label set by the noise ratio.
axis: target
source: "[[rolnick2018robust]]"
locator: "Section 5"
review: draft
---

A fraction $\frac{\alpha}{1+\alpha}$ of the training labels is replaced by a label drawn uniformly at random from all $m$ classes, the correct one included: the observed label is the correct one with probability $\frac{1}{1+\alpha}$ and any one class with probability $\frac{\alpha}{m(1+\alpha)}$, where $\alpha$ is the ratio of noisy labels to clean labels. The replacement is independent of the input.

> [!notation]
> - $\alpha$ — the ratio of noisy labels to clean labels in the diluted training set; the source writes it `$\alpha$`.

## Remarks

- The source writes the noise level this way in its analysis of the effective batch size (Section 5): "αn noisy labels that are sampled uniformly at random from the set { 1 , 2 , . . . , m }. Then, f ( x ) = f 0 ( x ) with probability 1 / (1 + α ) , and otherwise it is 1 , 2 , . . . , m , each with probability α / m (1+ α )" — a sentence in the prose, not in a numbered condition, so there is no single quoted passage to keep.
- [[Uniform label noise]] is the related condition in which the replacement is drawn from the incorrect classes only; with $m$ classes the two agree when the probabilities are matched by $\frac{p}{m-1} = \frac{\alpha}{m(1+\alpha)}$, i.e. a noise level of $\frac{\alpha(m-1)}{m(1+\alpha)}$ here — a computation of this article, as neither source states the equivalence. [[Uniform label noise]]'s remarks record that the random-label experiments of Zhang et al. (2017) draw the replacement uniformly from all the classes, the correct one included, in the same way.
- The source evaluates on a test set that is free from noisy labels (Section 3.1).