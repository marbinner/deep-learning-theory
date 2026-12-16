---
type: assumption
summary: The inputs of a sequence carry independent draws from a centred isotropic Gaussian on a window of positions and are zero at every later position, which are the positions unseen in training.
axis: data
source: "[[sabbaghi2024]]"
locator: "Section 5, the task description"
review: draft
---

An input is a sequence of vectors: the vectors at the first positions of a window are independent draws from the centred Gaussian with the identity covariance, and the vectors at every later position are the zero vector. The zero positions are the ones the model does not see in training, and at test time the same model is scored on inputs whose vectors are drawn at every position.

```quote
We consider a length-generalization scenario where, for a given integer $n_{1}\leq n$, the training set will include sequences $(x_{1},x_{2},\cdots,x_{n})$ where the values at the first $n_{1}$ positions are generated according to the Gaussian distribution, i.e. for $i\in[n_{1}]:x_{i}\sim\mathcal{N}(0,\mathbb{I}_{d})$, and the rest are zero-padded, i.e. for $i>n_{1}$ $x_{i}=\bm{0}\in\mathbb{R}^{d}$. At test time, however, the trained model will be evaluated according to the inputs $(x_{1},x_{2},\cdots,x_{n})$ where the values at all the positions are generated according to the Gaussian distribution. We can view the 0 padded positions as the "unseen" positions.
```

## Remarks

- The condition is on the inputs only. It says nothing about the map the model is asked to compute, and it is not [[Gaussian inputs with an isotropic covariance]]: there the covariance may be any positive multiple of the identity and every input is a draw from it, while here the positions after the window carry no randomness at all.
- The window has a fixed number of positions in training and the model is scored past it, so the condition is a condition on the data and not on the sizes at which the model is run; a result under it is about extrapolation to positions the training data never reached.