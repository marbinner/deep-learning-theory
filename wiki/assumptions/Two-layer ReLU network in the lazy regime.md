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

In this setup the parameters stay in a neighbourhood of their initial values during training, and the network stays close to its linearization there. This is the *lazy* regime.

```quote
We consider two-layer fully connected neural networks of the form [...] The network is trained according to the square loss on $n$ training examples [...] where $\theta$ is a small coefficient to control the effect of initialization [...] We first randomly initialize the parameters of the network, and run gradient descent for both layers. [...] For any $\epsilon,\delta>0$ and integer $k$, if $n\geq\widetilde{\Omega}(\epsilon^{-2}\cdot\max\{(\lambda_{r_{k}}-\lambda_{r_{k}+1})^{-2},M^{4}r_{k}^{2}\})$, $m\geq\widetilde{\Omega}(\mathrm{poly}(T,\lambda_{r_{k}}^{-1},\epsilon^{-1}))$, then with probability at least $1-\delta$, Algorithm 1 with $\eta=\widetilde{\mathcal{O}}(m^{-1}\theta^{-2})$, $\theta=\widetilde{\mathcal{O}}(\epsilon)$ satisfies
```

## Remarks

- The initialization is not in the list, because the sources differ in it. [[cao2021understanding]] train both layers, from a [[Gaussian initialization of both layers with a small output scale]]. [[basri2019convergence]] train the first layer only, from a [[Gaussian first layer with a fixed second layer of random signs]].
- Neither source sets a penalty on the weights.
- In [[cao2021understanding]] the parameters stay close to where training began: the proof of Theorem 4.2 shows by induction that all `T` gradient descent iterates are inside a ball of radius `O(T/(theta lambda_{r_k} sqrt(m)))` around the initialization, and the paper says its results are all in the neural tangent kernel regime or the lazy training regime (after Jacot et al. 2018 and Chizat et al. 2019). The network has finite width $m$; the neural tangent kernel itself is the limit of the inner product of the network gradients as the width goes to infinity (Section 3.3 of the source).
