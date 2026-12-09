---
type: assumption
summary: A two-layer ReLU network of large finite width, trained on the squared loss by gradient descent with a small learning rate, which is the setup in which the network stays close to its linearization at initialization.
source: "[[cao2021understanding]]"
locator: "Section 3.2 and Theorem 4.2"
assumes: ["[[Two-layer ReLU network (definition)]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Polynomially wide network]]"]
models: ["[[Two-layer network]]"]
review: draft
---

What the results on two-layer ReLU networks in the lazy regime share:

- the model is a [[Two-layer ReLU network (definition)|two-layer ReLU network]];
- it is trained on the [[squared loss]];
- by [[Gradient descent (definition)|gradient descent]] with a [[small constant learning rate]];
- and it is a [[polynomially wide network]].

With an initialization of a suitable scale, the parameters then stay in a neighbourhood of their initial values during training, and the network stays close to its linearization there. This is the *lazy* regime.

## Remarks

- The initialization is not in the list, because the sources differ in it. [[cao2021understanding]] train both layers, from a [[Gaussian initialization of both layers with a small output scale]]. [[basri2019convergence]] train the first layer only, from a [[Gaussian first layer with a fixed second layer of random signs]].
- Neither source sets a penalty on the weights.
