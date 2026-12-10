---
type: result
summary: A sufficiently wide fully connected network with twice differentiable activations, a Gaussian initialization and a positive-definite tangent kernel there satisfies the Polyak–Łojasiewicz inequality in a ball of any fixed radius.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2022loss]]"
locator: "Theorem 4"
assumes: ["[[Squared loss]]", "[[Twice differentiable activations]]", "[[Positive-definite tangent kernel at initialization]]", "[[Gaussian initialization of a fully connected network]]", "[[Polynomially wide network]]"]
independent-of: [target, algorithm]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f(x;\theta)$ be a fully connected network with $L$ layers and widths $m_1, \dots, m_L$, whose activations satisfy [[Twice differentiable activations]], and let $\theta_0$ be drawn from [[Gaussian initialization of a fully connected network]] with weight variance one before the scaling by the width and zero bias. Let $\hat\Theta_0$ be the $n \times n$ matrix of the tangent kernel on the training inputs at $\theta_0$, and suppose it satisfies [[Positive-definite tangent kernel at initialization]]. Let $\mathcal{L}(\theta) = \frac{1}{2} \sum_{i=1}^n \bigl( f(x_i;\theta) - y_i \bigr)^2$ be the [[Squared loss|squared loss]] on $n$ training examples. Then for every $\mu \in (0, \rho^2 \lambda_{\min}(\hat\Theta_0)/2)$ and every radius $r > 0$, if the smallest width among the hidden layers is [[Polynomially wide network|large enough]] — in particular

$$m = \tilde\Omega\left( \frac{n \, r^{6L-4}}{\bigl( \lambda_{\min}(\hat\Theta_0) - 2\mu/\rho^2 \bigr)^2} \right) ,$$

the loss satisfies the [[Polyak-Lojasiewicz condition (definition)|Polyak–Łojasiewicz inequality]] with constant $\mu$ on the ball of radius $r$ around $\theta_0$.

```quote
Consider the neural network $f({\mathbf{W}};{\mathbf{x}})$ in Eq.(17), and a random parameter setting ${\mathbf{W}}_{0}$ such that $W_{0}^{(l)}\sim\mathcal{N}(0,I_{m_{l}\times m_{l-1}})$ for $l\in[L+1]$. Suppose that the last layer activation $\sigma_{L+1}$ satisfies $|\sigma^{\prime}_{L+1}(z)|\geq\rho>0$ and that $\lambda_{0}:=\lambda_{min}(K({\mathbf{W}}_{0}))>0$. For any $\mu\in(0,\lambda_{0}\rho^{2})$, if the width of the network $$m=\tilde{\Omega}\left(\frac{nR^{6L+2}}{(\lambda_{0}-\mu\rho^{-2})^{2}}\right),$$ (18) then $\mu$-PL∗ condition holds the square loss function in the ball $B({\mathbf{w}}_{0},R)$.
```

> [!notation]
> - $r$ — the radius of the ball around the initialization in which the inequality holds.

## Proof

The source proves it in Section 4.2 and in the proof after Theorem 4: a network with a linear output layer has a Hessian whose norm is small at a sufficient width, so the tangent kernel stays close to its value at the initialization in the ball and keeps the smallest eigenvalue of $\hat\Theta_0$ up to a factor; a non-linear output layer is a linear-output network composed with an activation whose derivative is bounded away from zero, and the condition is preserved by that composition. Theorem 1 then turns the positive smallest eigenvalue of the tangent kernel into the inequality for the squared loss.

## Remarks

- The source writes the parameters `W`, the initialization `W_0`, the tangent kernel `K(W_0)` and the radius `R`; the wiki writes $\theta$, $\theta_0$, $\hat\Theta_0$ and $r$, because $R$ is the risk.
- The source's inequality is $\lVert \nabla \mathcal{L} \rVert^2 \ge \mu \mathcal{L}$, with a constant twice the wiki's; its range $(0, \lambda_0\rho^2)$ and its gap $\lambda_0 - \mu/\rho^2$ become $(0, \lambda_0\rho^2/2)$ and $\lambda_0 - 2\mu/\rho^2$ here.
- The source writes `L` for the number of hidden layers, and its width bound has the exponent $6L+2$. The wiki's $L$ is the depth, which counts the output layer, so the exponent here is $6L-4$ for the same network.
- The inequality is asserted on a ball, not on the whole parameter space: the source argues that the loss landscape of an over-parameterized system is typically not convex in any neighbourhood of a solution, and its Proposition 2 gives conditions under which it is not. The ball can have any fixed radius, and the width needed grows with it.
- The theorem is about the loss as a function of the parameters and involves no training: it holds whatever algorithm is used, and whatever the labels are.
- The source says the activations are assumed twice differentiable, which excludes ReLU, and that it believes the result holds for ReLU in the hidden layers; the theorem is stated for the network of its Eq. (17), which has no biases and divides each weight matrix by the square root of the width below it.
- The paper's Theorem 8 combines this result with the convergence of gradient descent under the condition in a ball, [[The Polyak-Lojasiewicz condition in a ball yields a global minimum and linear convergence]].
