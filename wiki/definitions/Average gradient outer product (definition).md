---
type: definition
kind: quantity
aliases: [AGOP, Average gradient outer product matrix]
summary: The average over the training inputs of the outer product of a predictor's gradient with itself, the covariance of its input gradients.
source: "[[beaglehole2024average]]"
locator: "Equation 1"
review: draft
---

Let $f$ be a differentiable predictor with vector output, trained on the training inputs $x_1, \dots, x_n$, and let $\nabla f(x_i)$ be the gradient of its output at $x_i$ with respect to its input. The **average gradient outer product** (AGOP) of $f$ over the training sample is the average of the outer products of these gradients with themselves,

$$G(f) = \frac{1}{n} \sum_{i=1}^{n} \nabla f(x_i)\, \nabla f(x_i)^\top .$$

It is a symmetric positive semi-definite matrix of the same size as the input. Its top eigenvectors are the input directions along which the predictor's output changes the most on average over the training sample, which is why the sources read them as the most relevant features of the data for the task.

> [!notation]
> - $G$ — the average gradient outer product of a predictor over the training sample. Here $G$ stands for the matrix itself, not for a kernel or a gradient.

```quote
The AGOP operator acts with respect to a dataset $X\in\mathbb{R}^{d_{0}\times N}$ and any model, that accepts inputs from the data domain $f:\mathbb{R}^{d_{0}\times 1}\rightarrow\mathbb{R}^{K\times 1}$, where $K$ is the number of outputs. Writing the (transposed) Jacobian of the model outputs with respect to its inputs as $\frac{\partial f(x)}{\partial x}\in\mathbb{R}^{d_{0}\times K}$, the AGOP is defined as: $\displaystyle\AGOP(f,X)\triangleq\frac{1}{N}\sum_{c=1}^{K}\sum_{i=1}^{N}\frac{\partial f(x_{ci})}{\partial x}\frac{\partial f(x_{ci})}{\partial x}^{\top}~.$ [...] Note while the AGOP is stated such that the derivative is with respect to the immediate model inputs $x$, we will also consider the AGOP where derivatives are taken with respect to intermediate representations of the model.
```

## Remarks

- The definition is of any differentiable predictor, a neural network or a kernel machine; nothing in it says the predictor was trained by gradient descent. The sources write the Jacobian transposed, so that each summand is an outer product of column vectors; for a scalar output this is the gradient outer product $(\nabla f)(\nabla f)^\top$.
- The AGOP of a learned predictor resembles the **expected gradient outer product** (EGOP) of the target function, the average of $\nabla f^\star \nabla f^\star$ over the data distribution, which is fixed by the population and the target and not by the model or the sample ([[beaglehole2024average]]). The EGOP carries the low-rank structure of the target; the AGOP is its sample-and-model counterpart.
- The AGOP can be taken with respect to the input of any layer of a network, the gradients then being of the sub-network above that layer with respect to that layer's activations; the [[Neural feature ansatz]] says a trained network's weight Gram matrices are proportional to these.
- The source's Equation 1 sums over the $K$ classes and over $i = 1, \dots$ `N` for each class, and divides by `N`; with the paper's convention that `N` is the total number of samples, $K$ the number of classes and $n$ the number per class (its Section 3.1), this is the average over all samples, though as printed the inner limit is `N`, not $n$. The definition here averages over the $n$ rows of the wiki's $X$.
- [[mallinar2024emergence]] reports that a line of prior works used the AGOP as a dimension-reduction tool for multi-index models, where the target depends on a low-rank subspace, before [[radhakrishnan2022mechanism]] proposed it as a mechanism of feature learning; on modular arithmetic the features it recovers are not low rank ([[mallinar2024emergence]]).