---
type: result
summary: In full batch on PTB, sign descent with momentum closes most of the gap between SGD with momentum and Adam, while at small batch sizes it can be worse than SGD.
rigor: empirical
provenance: published
source: "[[kunstner2023noise]]"
locator: "Section 4.1, Figures 5 to 7"
assumes: ["[[Penn Treebank]]", "[[Sign descent (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Why adaptive methods beat SGD on transformers]]"]
review: draft
---

On [[Penn Treebank|PTB]], [[Sign descent (definition)|sign descent]], which moves every coordinate by the same multiple of the sign of its gradient, can be worse than [[Stochastic gradient descent (definition)|SGD]] at small batch sizes, but it improves more than any other method as the batch size grows. In full batch, sign descent with momentum closes most of the gap between [[Stochastic gradient descent with momentum|SGD with momentum]] and [[Adam]], and can outperform Adam. Normalized gradient descent, which divides the step by the norm of the gradient, also scales better with the batch size than SGD but plateaus earlier than sign descent.

```quote
In full batch, sign descent with momentum closes most of the gap between SGD and Adam, and it can even outperform Adam on some problems.
```

## Method

The task is the word-level language model on PTB of the paper's Section 2, with the same batch sizes, constant step sizes tuned by a grid search separately at each batch size, and three random seeds (Section 2). Sign descent and normalized gradient descent are run with heavy-ball momentum on the transformed gradient, with momentum 0.9 and without momentum, and compared with SGD and Adam in the same way (Section 4.1). The claim about full batch is the comparison at the full training set, and the claim about small batches is that of the paper's Figures 5 and 7, where sign descent is the worst of the methods at the smallest batch sizes.

## Remarks

- The statement does not say that sign descent and Adam are the same algorithm: the source reports that Adam still outperforms sign descent at small batch sizes, and attributes that to the algorithmic differences between the two.
- The source offers the similarity of Adam to sign descent as an indication of how Adam wins, not as an explanation of why; it states that there is limited theory explaining the benefits of sign descent in deep learning, and that why sign descent works in the deterministic setting has not been explored.
- Sign descent is the procedure that [[Sign descent (definition)]] defines; the statement applies it with heavy-ball momentum, as the source does, and its setting is the PTB run that the note names.
- The gap in full batch is measured in training loss on a small transformer, as in [[The gap between SGD and Adam on a transformer does not shrink in full batch]].