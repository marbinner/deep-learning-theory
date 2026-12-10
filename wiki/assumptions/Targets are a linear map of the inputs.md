---
type: assumption
summary: The targets are a linear map of the inputs, so the input-output correlation matrix of the data is that map and the loss is minimized when the network learns it.
axis: target
source: "[[kleinman2024critical]]"
locator: "Section 3.1"
review: draft
---

The targets are a linear map of the inputs: the loss on a training set of i.i.d. samples is minimized when the composite map of the network equals the input-output correlation matrix

$$\Sigma^{yx} = \frac{1}{N} \sum_{i=1}^{N} y^{(i)} {x^{(i)}}^\top ,$$

so the task is to learn that matrix, and the network has learned it when its composite map equals $\Sigma^{yx}$.

```quote
The loss will be minimized when ${\bf\Sigma}^{yx}={\bf\Omega}$, and hence when $\bar{{\bf\Omega}}\equiv{{\bf U}}^{T}{\bf\Omega}{{\bf V}}={{\bf S}}$, or the network has learned the task-appropriate singular values.
```

> [!notation]
> - $N$ — the number of training examples.

## Remarks

- In the task of Figure 2 of [[kleinman2024critical]] the inputs are one-hot vectors, so the features are already orthogonal and whitened, and the output is the columns of $\Sigma^{yx}$ (Appendix A.1 of the source).
- The condition is about the target alone: it says nothing about the architecture, the algorithm or the run, and a result that holds under a linear target and also under another target lists the part under `independent-of` rather than `assumes`.