---
type: result
summary: A deep network trained on a high-rank linear least-squares task reaches a higher training loss than a shallow one, and the loss grows with depth and with the rank of the task.
rigor: empirical
provenance: published
source: "[[huh2023low]]"
locator: "Section 1 and Figure 3"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Squared loss]]", "[[Bias-free fully connected ReLU network]]", "[[Noiseless linear target]]"]
unreported: [initialization]
shows: ["[[Low-rank bias]]"]
models: ["[[Matrix factorization]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

ReLU networks of varying depth, trained by least squares with SGD on synthetic linear tasks $T = F X$ with target rank in $\{1, 4, 16, 32, 64\}$, show that depth hurts the ability to fit the task as its rank grows: shallow networks reach zero training loss, while the converged training loss of deeper networks grows with both depth and task rank. The source offers two readings of this: improper optimization, and the hypothesis that deep over-parameterized networks are biased towards low effective rank solutions.

> [!notation]
> - $T$ — the target matrix of the linear task: the labels are its columns, $T = F X$.

```quote
The results reveal that deeper networks touted for their ability to model complex functions struggle to fit even (high-rank) linear functions. In contrast, shallower networks perfectly minimize the loss. [...] The second possibility is our hypothesis that deep over-parameterized networks are biased to find low effective rank solutions. Results in Figure 3 corroborate this hypothesis, but the problem is that the concept of rank is not defined for a non-linear network.
```

## Method

The measurements are the source's: ReLU networks of several depths, trained with SGD on least-squares tasks $T = F X$ for randomly sampled inputs $X$ and target matrices $F$ of rank $1, 4, 16, 32, 64$; the converged training loss is reported against depth and task rank in the source's Figure 3. Hyper-parameters were searched over a wide range, detailed in Appendix F of [[huh2023low]].

## Remarks

- The result is empirical. The source notes that an optimizer that perfectly minimized the training error might exist but that it does not know of one, and that the result is consistent with earlier work in which $8$-layer networks reached zero training error on random data, because those networks were not deeper and image prediction is not, loosely speaking, a full-rank prediction problem.
- The rank of a non-linear network's map is not defined; the source therefore turns to the effective rank of the feature embeddings for the rest of the paper.
- This finding is the entry point of [[huh2023low]]: it motivates the measurements in [[Deep networks are biased towards low-rank embeddings of the data]].
