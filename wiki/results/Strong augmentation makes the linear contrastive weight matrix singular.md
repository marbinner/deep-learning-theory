---
type: result
summary: With fixed update matrix and strong augmentation, the weight matrix of the linear contrastive model trained by gradient flow has vanishing singular values.
rigor: proved
kind: theorem
provenance: published
source: "[[jing2022dimensional]]"
locator: "Theorem 1"
assumes: ["[[Linear contrastive embedding model]]", "[[InfoNCE loss]]", "[[Gradient flow (definition)]]", "[[Strong augmentation in the linear contrastive model]]"]
shows: ["[[Dimensional collapse]]"]
uses: ["[[Lemma 2 of the linear contrastive model]]"]
explains: ["[[Dimensional collapse]]"]
about: ["[[Contrastive learning theory]]"]
review: draft
---

In the [[Linear contrastive embedding model|linear contrastive model]] trained by [[Gradient flow (definition)|gradient flow]], with the update matrix $M$ fixed and the augmentation [[Strong augmentation in the linear contrastive model|strong]] so that $M$ has a negative eigenvalue, the weight matrix $W^{(1)}$ has vanishing singular values: as $t \to \infty$ it becomes rank deficient, some of its singular values tending to $0$.

```quote
Theorem 1. With fixed matrix $X$ (defined in Eqn 6) and strong augmentation such that $X$ has negative eigenvalues, the weight matrix $W$ has vanishing singular values.
```

## Remarks

- The proof (Appendix B.3 of the source) solves $\frac{\mathrm{d}}{\mathrm{d}t} W^{(1)} = W^{(1)} M$ as $W^{(1)}(t) = W^{(1)}(0) \exp(M t)$; with an eigen-decomposition of $M$, a negative eigenvalue makes $\exp(Mt)$ rank deficient as $t \to \infty$.
- The source writes the update matrix as `X` and the weight matrix as `\textbf{W}`; this wiki writes $M$ and $W^{(1)}$, because $X$ is the matrix of the training inputs throughout the wiki.
- The source proves it for a fixed $M$; in the actual dynamics $M$ depends on the batch and on $W^{(1)}$ through the softmax weights $\alpha_{ij}$.
- [[Dimensional collapse occurs in SimCLR embeddings on ImageNet|The collapse observed in SimCLR]] is not a claim of this theorem: the theorem is about a linear model, the observation is about a trained network.