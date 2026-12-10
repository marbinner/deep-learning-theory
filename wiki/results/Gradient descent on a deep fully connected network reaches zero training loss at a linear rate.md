---
type: result
summary: Gradient descent from a Gaussian initialization on a sufficiently wide deep fully connected network with a smooth activation decreases the squared training loss by a constant factor at every step, so the loss reaches zero.
rigor: proved
kind: theorem
provenance: published
source: "[[du2019gradient]]"
locator: "Theorem 5.1"
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Linear convergence of the training loss]]"]
assumes: ["[[Fully connected network with a width-normalized activation]]", "[[Activation that is Lipschitz with a Lipschitz derivative]]", "[[Analytic activation that is not a polynomial]]", "[[Inputs on the unit sphere]]", "[[No two training inputs are parallel]]", "[[Bounded labels]]", "[[Squared loss]]", "[[Standard Gaussian initialization of a width-normalized network]]", "[[Gradient descent (definition)]]", "[[Width exponential in the depth]]"]
review: draft
---

Let $f$ be a [[Fully connected network with a width-normalized activation|width-normalized network]] of depth $L$ and width $m$ in every hidden layer, whose activation is [[Activation that is Lipschitz with a Lipschitz derivative|Lipschitz with a Lipschitz derivative]] and is [[Analytic activation that is not a polynomial|analytic and not a polynomial]]. Let the training inputs lie on the unit sphere, with no two of them parallel, and let the labels be bounded. Train the network by [[Gradient descent (definition)|gradient descent]] with a constant learning rate $\eta$ on the squared loss

$$\mathcal{L}(\theta) = \frac{1}{2}\sum_{i=1}^{n}\bigl(f(x_i; \theta) - y_i\bigr)^2,$$

from the [[Standard Gaussian initialization of a width-normalized network|standard Gaussian initialization]]. Let

$$\lambda_0 = \lambda_{\min}\bigl(K^{(L-1)}(X, X)\bigr)$$

be the smallest eigenvalue of the [[Recursive kernel of a width-normalized network|recursive kernel]] of the last hidden layer on the training inputs; it is positive. If the width is at least

$$m = \Omega\left(2^{O(L)} \max\left\{\frac{n^{4}}{\lambda_0^{4}},\ \frac{n}{\delta},\ \frac{n^{2}\log(Ln/\delta)}{\lambda_0^{2}}\right\}\right)$$

and the learning rate is at most

$$\eta = O\left(\frac{\lambda_0}{n^{2}\,2^{O(L)}}\right),$$

then, with probability at least $1 - \delta$ over the random initialization, the training loss at every step $t = 1, 2, \dots$ satisfies

$$\mathcal{L}(\theta_t) \le \left(1 - \frac{\eta\lambda_0}{2}\right)^{t} \mathcal{L}(\theta_0).$$

The training loss therefore converges to zero at a [[Linear convergence of the training loss|linear rate]], and the required width is a polynomial in the number of samples, in the inverse of the smallest eigenvalue and in the inverse of the failure probability.

> [!notation]
> - $\lambda_0$ — the smallest eigenvalue of the kernel matrix of the last hidden layer on the training inputs.
> - $\delta$ — the failure probability of the width bound.

```quote
Assume for all $i\in[n]$, $\left\|\mathbf{x}_{i}\right\|_{2}=1$, $\left|y_{i}\right|=O(1)$ and the number of hidden nodes per layer

$\displaystyle m=\Omega\left(2^{O(H)}\max\left\{\frac{n^{4}}{\lambda_{\min}^{4}\left(\mathbf{K}^{(H)}\right)},\frac{n}{\delta},\frac{n^{2}\log(\frac{Hn}{\delta})}{\lambda_{\min}^{2}\left(\mathbf{K}^{(H)}\right)}\right\}\right)$

where $\mathbf{K}^{(H)}$ is defined in Equation (7).
If we set the step size

$$\eta=O\left(\frac{\lambda_{\min}\left(\mathbf{K}^{(H)}\right)}{n^{2}2^{O(H)}}\right),$$

then with probability at least $1-\delta$ over the random initialization the loss, for $k=1,2,\ldots$, the loss at each iteration satisfies

$\displaystyle L(\mathbf{\theta}(k))\leq\left(1-\frac{\eta\lambda_{\min}\left(\mathbf{K}^{(H)}\right)}{2}\right)^{k}L(\mathbf{\theta}(0)).$
```

## Proof

The source proves it in Appendix B by induction on the step, with the quantity $\lVert y - u(k) \rVert^2$ in place of the loss, where $u_i(k) = f(x_i; \theta_k)$ are the outputs at step $k$. The induction has three parts.

- **The kernel at initialization has a positive smallest eigenvalue.** Lemma B.2 shows that $\lambda_{\min}(\hat K^{(L-1)}(0)) \ge 3\lambda_0/4$ with the stated probability, where $\hat K^{(L-1)}(0)$ is the kernel of the last hidden layer at the initial parameters; the perturbation of the kernel from one layer to the next is analysed in Appendix E.
- **The parameters stay near their initialization.** Lemma B.5 bounds the displacement of every weight matrix and of the output layer in Frobenius norm by $R'\sqrt{m}$, where $R'$ is of order $\sqrt{n}$ times the initial error over $\lambda_0$, times $2^{O(L)}$ in the depth and $1/\sqrt{m}$; with the width of the theorem $R'$ is at most a small constant, so the displacement is at most $R\sqrt{m}$ for a constant $R$ (Lemma B.5 and the proof of Theorem 5.1).
- **The kernel therefore stays close to its initial value.** Lemma B.4 translates the displacement of the parameters into a displacement of the kernel: if the parameters have moved by that much, then $\lVert \hat K^{(L-1)}(k) - \hat K^{(L-1)}(0) \rVert_2 \le \lambda_0/4$, so the smallest eigenvalue of the kernel at every step is at least $\lambda_0/2$. The amplification from the displacement to the kernel carries the factor $2^{O(L)}$, which is where the exponential dependence of the width on the depth comes from.

With the smallest eigenvalue bounded below, one step of gradient descent removes at least $\eta\lambda_0$ of the squared error, and the two perturbation terms of the step are each at most an eighth of it when the learning rate is as small as stated. This gives the factor $1 - \eta\lambda_0/2$ of the statement.

## Remarks

- The source counts the depth as the number $H$ of hidden layers and writes the loss as $L$; here the depth is $L$ and the loss is $\mathcal{L}$, so its $H$ is this $L - 1$ and its $2^{O(H)}$ is $2^{O(L)}$.
- The width required grows exponentially in the depth for this architecture. The source identifies the cause: the perturbation of the kernel from the first layer to the last is amplified by a factor $2^{O(H)}$ (Equation (4), Section 4). [[Gradient descent on a depth-scaled residual network reaches zero training loss at a linear rate]] removes it with residual connections.
- The learning rate is required to fall exponentially with the depth as well, for the same reason.
- The theorem does not require the labels to be realizable and does not bound the test loss.
