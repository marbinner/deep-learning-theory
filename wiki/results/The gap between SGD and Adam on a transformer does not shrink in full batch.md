---
type: result
summary: On PTB, enlarging the minibatch to the full training set does not reduce the gap between SGD and Adam, and Adam without momentum still beats SGD with momentum in the large-batch setting.
rigor: empirical
provenance: published
source: "[[kunstner2023noise]]"
locator: "Section 3, Figure 2, and contributions 1 and 2"
assumes: ["[[Penn Treebank]]", "[[Stochastic gradient descent (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Why adaptive methods beat SGD on transformers]]"]
review: draft
---

On the word-level language-modelling task of [[Penn Treebank|PTB]], with the step size of each method tuned by a grid search at every batch size, the gap in training loss between [[Stochastic gradient descent (definition)|SGD]] and [[Adam]] does not shrink when the minibatch is enlarged from a small batch to the full training set: it is similar or larger in full batch, and the gap between the same optimizer with and without momentum grows. [[Stochastic gradient descent with momentum|SGD with momentum]] remains behind Adam without momentum in the large-batch setting. The source describes the full-batch run as one in which stochasticity is removed, and reads the persistence of the gap as evidence that the advantage of Adam is not primarily due to robustness to noise.

```quote
Noise is not the key contributor to the performance gap between SGD and Adam on transformers. Removing noise by running in full batch does not reduce the gap (Figure 2).
```

## Method

The language model is a small transformer trained on PTB, with the batch sizes labelled small, medium, large and extra large, each about four times the previous one, and a final run on the full training set, from which at most 0.5% of the examples are removed so that it divides evenly into batches (Section 2 and Appendix A). The step size is constant and tuned by a grid search separately at each batch size, repeated for three random seeds, with momentum fixed at 0.9 when it is used and the other constants at the defaults (Section 2). The source measures training loss, at a comparable number of iterations and over the full runs (Section 3, Figures 2 to 4).

## Remarks

- The source reports the same finding on WikiText-2 and SQuAD and reports the trend less clearly on its two image tasks; this statement is restricted to the PTB run that the note names.
- The runs use a constant step size and are stopped early in the paper's terms; the source says that warmup or decay might change the behavior of SGD (Section 5.1).
- The statement does not say that noise never matters; it says that the gap persists without it. The source states that this casts doubt on an account in which the gap is caused by a more robust estimate of the gradient.