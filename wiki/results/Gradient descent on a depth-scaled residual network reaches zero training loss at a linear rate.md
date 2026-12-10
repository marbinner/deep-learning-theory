---
type: result
summary: Gradient descent on a depth-scaled residual network of polynomial width decreases the squared training loss by a constant factor at every step, so the loss reaches zero.
rigor: proved
kind: theorem
provenance: published
source: "[[du2019gradient]]"
locator: "Theorem 6.1"
shows: ["[[Linear convergence of the training loss]]"]
assumes: ["[[Residual network with depth-scaled branches]]", "[[Activation that is Lipschitz with a Lipschitz derivative]]", "[[Analytic activation that is not a polynomial]]", "[[Inputs on the unit sphere]]", "[[No two training inputs are parallel]]", "[[Bounded labels]]", "[[Squared loss]]", "[[Standard Gaussian initialization of a width-normalized network]]", "[[Gradient descent (definition)]]", "[[Polynomially wide network]]"]
review: draft
---

Let $f$ be a [[Residual network with depth-scaled branches|residual network with depth-scaled branches]] of depth $L$ and width $m$ in every hidden layer, whose activation is [[Activation that is Lipschitz with a Lipschitz derivative|Lipschitz with a Lipschitz derivative]] and is [[Analytic activation that is not a polynomial|analytic and not a polynomial]]. Let the training inputs lie on the unit sphere, with no two of them parallel, and let the labels be bounded. Train the network by [[Gradient descent (definition)|gradient descent]] with a constant learning rate $\eta$ on the squared loss

$$\mathcal{L}(\theta) = \frac{1}{2}\sum_{i=1}^{n}\bigl(f(x_i; \theta) - y_i\bigr)^2$$

from the [[Standard Gaussian initialization of a width-normalized network|standard Gaussian initialization]], with the entries of every weight matrix and of the output layer independent standard normal. Let $\lambda_0 > 0$ be the smallest eigenvalue of the Gram matrix that the source defines for this architecture (Definition 6.1 of [[du2019gradient]]), the limit of the block of the tangent kernel that the last hidden layer induces, evaluated on the training inputs. If the width is at least

$$m = \Omega\left(\max\left\{\frac{n^{4}}{\lambda_0^{4}\,L^{6}},\ \frac{n^{2}}{\lambda_0^{2}\,L^{2}},\ \frac{n}{\delta},\ \frac{n^{2}\log(Ln/\delta)}{\lambda_0^{2}}\right\}\right)$$

and the learning rate is at most

$$\eta = O\left(\frac{\lambda_0\,L^{2}}{n^{2}}\right),$$

then, with probability at least $1 - \delta$ over the random initialization, the training loss at every step $t = 1, 2, \dots$ satisfies

$$\mathcal{L}(\theta_t) \le \left(1 - \frac{\eta\lambda_0}{2}\right)^{t} \mathcal{L}(\theta_0).$$

The training loss therefore converges to zero at a [[Linear convergence of the training loss|linear rate]], at a width that is a polynomial in the number of samples and in the depth.

> [!notation]
> - $\lambda_0$ — the smallest eigenvalue of the kernel matrix of the last hidden layer on the training inputs.
> - $\delta$ — the failure probability of the width bound.

```quote
Assume for all $i\in[n]$, $\left\|\mathbf{x}_{i}\right\|_{2}=1$, $\left|y_{i}\right|=O(1)$ and the number of hidden nodes per layer

$\displaystyle m=$
$\displaystyle\Omega\left(\max\left\{\frac{n^{4}}{\lambda_{\min}^{4}\left(\mathbf{K}^{(H)}\right)H^{6}},\frac{n^{2}}{\lambda_{\min}^{2}(\mathbf{K}^{(H)})H^{2}},\right.\right.$

$\displaystyle~~~~~~~~~~~~~~~~\left.\left.\frac{n}{\delta},\frac{n^{2}\log\left(\frac{Hn}{\delta}\right)}{\lambda_{\min}^{2}\left(\mathbf{K}^{(H)}\right)}\right\}\right).$

If we set the step size $\eta=O\left(\frac{\lambda_{\min}\left(\mathbf{K}^{(H)}\right)H^{2}}{n^{2}}\right)$, then with probability at least $1-\delta$ over the random initialization we have for $k=1,2,\ldots$

$\displaystyle L(\mathbf{\theta}(k))\leq\left(1-\frac{\eta\lambda_{\min}\left(\mathbf{K}^{(H)}\right)}{2}\right)^{k}L(\mathbf{\theta}(0)).$
```

## Proof

The source proves it in Appendix C by the same induction as for the fully connected network, with the kernel and the perturbation analysis of the residual architecture. The difference is the size of the perturbation: the amplification from the displacement of a weight matrix to the displacement of the kernel is $(1 + O(1/H))^{H} = O(1)$ instead of $2^{O(H)}$, because each layer adds its branch to the state it was given rather than replacing it (Equation (5), Section 4). That is why the width bound is polynomial in the depth and the learning rate is only polynomially small.

## Remarks

- The source counts the depth as $H$, the number of hidden layers; here it is $L$, counting the output layer, so the source's $H$ is $L - 1$ and its $H^{6}$ and $H^{2}$ are $(L-1)^{6}$ and $(L-1)^{2}$.
- The source's architecture is not the standard residual network: it has a skip connection at every layer rather than every second layer (Section 3.3, footnote 4).
- The bound does not depend on the accuracy that is asked for: because the width does not depend on it, the theorem gives convergence to zero loss and not only to a loss below a threshold (Section 2).
- The source shows in Appendix F.2 that this smallest eigenvalue is positive under the same condition on the inputs, and that it does not depend inverse exponentially on the depth.
- The theorem does not bound the test loss and is stated for gradient descent, not for stochastic gradient.
