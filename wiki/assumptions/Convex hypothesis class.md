---
type: assumption
summary: The hypothesis class is a convex subset of the parameter space, so the average of hypotheses in the class is again in the class.
axis: architecture
source: "[[hazan2019introduction]]"
locator: "Section 9.2"
uses: ["[[Hypothesis class]]"]
review: draft
---

The hypothesis class is a convex subset of the Euclidean parameter space: identifying each hypothesis with its parameter vector, for any two hypotheses $\theta, \theta'$ in the class and any $\lambda \in [0, 1]$, the combination $\lambda \theta + (1-\lambda)\theta'$ is also in the class. In particular the average of any number of hypotheses in the class is in the class.

```quote
For this reduction we assumed that the concept (hypothesis) class is a convex subset of Euclidean space. A similar reduction can be carried out for discrete hypothesis classes (see exercises). In fact, the technique we explore below will work for any hypothesis set ${\mathcal{H}}$ that admits a low regret algorithm, and can be generalized to infinite hypothesis classes that are known to be learnable.
```

## Remarks

- The source writes a hypothesis as `h` and the hypothesis class as `{\mathcal{H}}\subseteq\mathbb{R}^{d}`; this note writes the parameter vector $\theta$ and $\mathbb{R}^p$, as the wiki does for parameters, and refers to the class in words to avoid the wiki's $\mathcal{H}$ for the Hilbert space.
- The condition restricts the architecture part of the setup, the function class from which the learner chooses. It is used by [[Online-to-batch conversion bounds excess risk with high probability]], where the returned predictor is an average of the hypotheses played online.
- The source notes that a similar reduction can be carried out for discrete hypothesis classes, but the theorem and proof cited here assume the convexity of the class.
