---
type: assumption
aliases: [Realizable data, Zero-training-error data]
summary: The training labels are realised by a linear predictor, so the training loss with no penalty can reach zero.
axis: data
source: "[[gunasekar2018characterizing]]"
locator: "Section 2"
review: draft
---

The training data $\{(x_i, y_i)\}_{i=1}^{n}$ is **realizable**: some linear predictor fits every example exactly, so that

$$\min_{w} \mathcal{L}(w) = 0, \qquad \mathcal{G} = \{w : \forall i,\; w^\top x_i = y_i\} \ne \emptyset ,$$

where $\mathcal{L}$ is the empirical loss of the [[linear predictor]] and $\mathcal{G}$ its set of global minima.

```quote
We are particularly interested in the case where $N<d$ and the observations are realizable, i.e., $\min_{w}\mathcal{L}(w)=0$. Under these conditions, the optimization problem in eq. (1) is underdetermined and has multiple global minima denoted by $\mathcal{G}=\{w:\mathcal{L}(w)=0\}=\{w:\forall n,\;\left\langle w,x_{n}\right\rangle=y_{n}\}.$
```

> [!notation]
> - $\mathcal{G}$ — the set of weight vectors that fit the training data exactly.

## Remarks

- The condition is on the data and the labels, not on what training returns: [[Interpolation of the training data]] says the learned model fits the data, and [[Convergence to a global minimum that fits the data]] says training converges to such a fit.
- For a loss with a unique finite root, such as the squared loss, every global minimum of the empirical loss fits the data exactly, so the set $\mathcal{G}$ is the same for every such loss.
- The source states the condition for the underdetermined case of fewer training examples than parameters, where $\mathcal{G}$ is an affine set; the definition above keeps the case of at least as many examples as parameters, where $\mathcal{G}$ is a single point and the choice among minimizers is empty. This extension is the note's, not the source's.