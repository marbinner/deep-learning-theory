---
type: definition
kind: quantity
summary: The average over the training examples of the squared norm of the model's gradient with respect to its parameters, the regularizer that decides which zero-error points label-noise SGD repels.
source: "[[blanc2020implicit]]"
locator: "Section 2, Eq. (3)"
review: draft
---

For a model $f(x;\theta)$ and training inputs $x_1, \dots, x_n$, the **implicit regularizer** of label-noise stochastic gradient descent is

$$\mathrm{reg}(\theta) = \frac{1}{n} \sum_{i=1}^{n} \lVert \nabla_\theta f(x_i; \theta) \rVert^2 ,$$

the average squared Euclidean norm of the gradient of the model's output at each training input with respect to the parameters.

> [!notation]
> - $\mathrm{reg}(\theta)$ — the implicit regularizer of label-noise stochastic gradient descent: the average squared norm of the model's parameter gradient over the training inputs.

```quote
Specifically, letting $h(x_{i},\theta)$ denote the prediction at point $x_{i}$ corresponding to parameters $\theta$, the implicit regularizer is defined as

$$reg(\theta)=\frac{1}{n}\sum_{i=1}^{n}\|\nabla_{\theta}h(x_{i},\theta)\|_{2}^{2}.$$
```

## Remarks

- The source writes the model as `h(x,θ)` and the regularizer as `reg(θ)`; the wiki writes the model $f(x;\theta)$ and keeps $\mathrm{reg}(\theta)$ because no wiki-wide symbol stands for this quantity.
- At a parameter vector that fits the training data exactly, the Hessian of the squared loss has a Gauss–Newton part equal to the average outer product of the model gradients, whose trace is this regularizer. The connection is why the regularizer can be read as a curvature.
- The regularizer is a property of the model and the training inputs. It does not involve the labels, so two parameter vectors that fit the data exactly can have different values of it.