---
type: concept
summary: "Gradient descent on a sufficiently wide network reaches zero training loss at a linear rate, because the kernel it follows stays fixed."
home: "[[Optimization]]"
prerequisites: ["[[Neural tangent kernel]]", "[[Lazy training]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Gradient descent on a network with a smooth activation, started from a Gaussian initialization and wide enough, drives the squared training loss to zero at a geometric rate, set by the smallest eigenvalue of the network's kernel on the training inputs; the width that suffices is polynomial in the sample size, exponential in the depth for a plain fully connected network and polynomial in the depth for a residual one.

**Global convergence in the kernel regime** is the body of results that turn the picture of the [[neural tangent kernel]] into a theorem about optimisation. In the infinite-width limit the tangent kernel of a network stops moving, and training by gradient descent becomes kernel gradient descent with a fixed kernel ([[jacot2018neural]]); that limit describes the dynamics on a finite horizon, and [[du2019gradient]] note that it does not establish convergence to a global minimiser (Section 2 of the paper). Their paper proves the finite-width version: at a width that is a polynomial in the number of samples and, for a residual network, in the depth, the kernel of a deep network stays close to its value at initialization for the whole run, so the training error contracts by a constant factor at every step and reaches zero. The proof is where the word *regime* earns its place: the run is not merely well described by a fixed kernel, it is controlled by how little the kernel moves, and the width needed is the price of that control.

## Intuition

> [!notation]
> - $\hat y_t$ — the vector of the network's outputs on the training inputs at step $t$. The source writes it `u`.
> - $r_t$ — the residual $y - \hat y_t$: the vector of errors on the training inputs at step $t$.
> - $G_t$ — the matrix of the last hidden layer's block of the tangent kernel on the training inputs, at the parameters of step $t$.

A step of gradient descent changes the outputs on the training inputs by the inner product of the parameter change with the gradient of each output. Collecting the gradients into the matrix of their inner products gives the [[Neural tangent kernel (definition)|tangent kernel]] on the training inputs, $\hat\Theta_t(X, X)$, and the source writes one step of the algorithm as a contraction of the residual $y - \hat y_t$, where $\hat y_t$ is the vector of outputs at step $t$ (Section 4 of [[du2019gradient]]). If the matrix were fixed at a positive definite $\hat\Theta(X, X)$, the residual would contract by the factor $1 - \eta\lambda_{\min}(\hat\Theta(X, X))$ at every step, and the squared residual by its square, for a learning rate $\eta$ below $1/\lambda_{\max}(\hat\Theta(X, X))$.

The whole question is therefore whether the kernel moves. In a network of width $m$ the kernel is an average over the $m$ units of the last hidden layer. A step of gradient descent moves the weights of that layer by an amount that falls as $1/\sqrt{m}$: the output is a sum of $m$ branches divided by $\sqrt{m}$, so the derivative with respect to those weights carries that factor. The gradient with respect to the weights of an earlier hidden layer $l$ carries the smaller factor $m^{-(L-l)/2}$ (the gradient formula at the start of Appendix B of [[du2019gradient]]). An average of $m$ terms that each move a little can still move, but the source shows that, for as long as the run lasts, every weight matrix stays within $R'\sqrt{m}$ of its initialization in Frobenius norm, where $R'$ carries a factor $2^{O(L)}$ in the depth and $1/\sqrt{m}$, and the width of the theorem makes $R'$ at most a constant (Lemma B.5 of [[du2019gradient]]). With the $1/\sqrt{m}$ that the derivative with respect to those weights carries, this keeps the kernel within $\lambda_0/4$ of its initial value (Lemma B.4). The kernel at the start is close to its infinite-width value (Lemma B.2), which the source shows in Appendix E by induction with Malliavin calculus rather than by a simple concentration inequality; it stays close to its start (Lemma B.4); the two facts together keep its smallest eigenvalue above half its initial value for the whole run, and the contraction is uniform in the step.

What the argument needs beyond width is a kernel that is genuinely positive definite on the training inputs. That is a condition on the data and the activation, not on the width: no two inputs may be parallel, and the activation must be analytic and not a polynomial. Under those conditions the smallest eigenvalue is strictly positive (Proposition F.1 of [[du2019gradient]]), and the width bound, which depends on its inverse, is finite.

## The smallest model that shows it

The smallest setting is a network with one hidden layer and no biases, in the parameterization of the source with $\kappa_\varphi = 1$ (Section 3.3 of [[du2019gradient]]):

$$f(x; \theta) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j\, \varphi\bigl(w_j^\top x\bigr),$$

with every entry of the $w_j$ and of $a$ standard normal. The part of the tangent kernel that comes from the hidden weights is

$$G_{ij} = \frac{1}{m}\sum_{r=1}^{m} a_r^2\, \varphi'\bigl(w_r^\top x_i\bigr)\, \varphi'\bigl(w_r^\top x_j\bigr)\, x_i^\top x_j,$$

the last hidden layer's block of the tangent kernel. As $m$ grows, the average over the units concentrates on

$$K^{(1)}(x_i, x_j) = \mathbb{E}\bigl[\varphi'(u)\,\varphi'(v)\bigr]\, x_i^\top x_j,$$

where $(u, v)$ is a centred Gaussian pair whose covariance is the $2 \times 2$ matrix of the inner products of $x_i$ and $x_j$. This is the [[Recursive kernel of a width-normalized network|recursive kernel]] of the last hidden layer (Definition 5.1 of [[du2019gradient]]), and it does not depend on the parameters.

The contraction is now visible without any of the depth. Write $\hat y_t$ for the outputs on the training inputs and $r_t = y - \hat y_t$ for the residual. The source's proof writes one step as

$$r_{t+1} = \bigl(I - \eta\, G_t\bigr)\, r_t,$$

up to a remainder of order $\eta^2$, where $G_t$ is the matrix above at the parameters of step $t$ (Section 4 and Appendix A of [[du2019gradient]]). If the smallest eigenvalue at initialization is at least $3\lambda_0/4$, where $\lambda_0$ is the smallest eigenvalue of $K^{(1)}(X, X)$, and $G_t$ stays within $\lambda_0/4$ in operator norm of its value at initialization, then its smallest eigenvalue is at least $\lambda_0/2$ at every step (Lemmas B.2 and B.4 of [[du2019gradient]]), and a small enough step size makes the remainder negligible (Lemmas B.6 and B.7). The squared residual then falls by a constant factor per step, and the bound on the width is what makes $G_t$ stay put. For one hidden layer that bound is a polynomial in the number of samples: this is Theorem 5.1 of [[du2019gradient]] with $L = 2$.

The exponential dependence on the depth comes from stacking that one layer. In a fully connected network the perturbation of the kernel that a displacement of the weights causes is amplified by a factor $2^{O(L)}$ from the first layer to the last, so the width has to outgrow that factor; in a residual network each layer adds its branch to the state it was given instead of replacing it, the amplification is only $(1 + O(1/L))^{L} = O(1)$, and the required width is polynomial in the depth (Equations (4) and (5), Section 4 of [[du2019gradient]]).

## Formal statement

The guarantee for a deep fully connected network is the source's warm-up result, and it is the version in which the cost of depth is plainest: the width grows exponentially with the depth, and so does the inverse of the learning rate.

![[Gradient descent on a deep fully connected network reaches zero training loss at a linear rate]]

The same argument with the residual architecture removes the exponential. Its statement has its own recursive kernel, the same form of rate and the same assumptions on the data and the activation.

![[Gradient descent on a depth-scaled residual network reaches zero training loss at a linear rate]]

Both theorems are stated in terms of $\lambda_0$, the smallest eigenvalue of the kernel matrix of the architecture on the training inputs. For the fully connected architecture the next statement says when it is positive, which is what makes the width bound meaningful; the source proves the corresponding positivity for the residual architecture, under the same conditions on the data and the activation, in Proposition F.2.

![[The recursive kernel of a width-normalized network is positive definite when no two inputs are parallel]]

The three statements together give the page's claim: a positive smallest eigenvalue from the data and the activation, a width large enough to freeze the kernel, and gradient descent on the squared loss contracting the training error to zero.

## Evidence and limits

- **What is proved, and what is not.** The theorems are about the training loss. The source says so in its conclusion and lists a guarantee of low test loss as future work (Section 8 of [[du2019gradient]]). Nothing on this page bounds the test error of the trained network: the source notes that existing work only shows that gradient descent works in the same situations as kernel and random feature methods, and what such a method can learn is the subject of [[Limitations of the kernel regime]] (Section 8 of [[du2019gradient]]).
- **The width is polynomial but large.** For the residual network the source's bound is the largest of four terms, the first of which is of order $n^4/(\lambda_0^4 L^6)$, and the authors note that realistic networks have a number of parameters, not a width, that is a large constant multiple of the sample size (Section 8 of [[du2019gradient]]). The theorem does not say that a practical network is in the regime.
- **The activation is smooth.** The source assumes an activation that is Lipschitz with a Lipschitz derivative; its guiding example is softplus (Section 3.2 of [[du2019gradient]]) and the sigmoid is named as another (Section 1). The rectified linear unit has no derivative at the origin and is not covered by this condition.
- **The rate is only as good as the smallest eigenvalue.** The theorems determine the loss by $\lambda_0$, which is a property of the data and the kernel, and they do not bound it from below beyond positivity. A small $\lambda_0$ both slows the rate and raises the required width, by a power of its inverse.
- **It is gradient descent, not stochastic gradient.** The source analyses the full-batch algorithm and expects the analysis to extend to stochastic gradient with the same rate (Section 8 of [[du2019gradient]]).
- **The kernel regime is a limit of the argument, not an assumption of it.** The infinite-width analysis of [[jacot2018neural]] gives the kernel and the trajectory in the limit; the source notes that it does not establish convergence of gradient flow to a global minimiser, and presents its own result as the finite-width, finite-step, convergent version (Section 2 of [[du2019gradient]]). What the two share is the object: the kernel that controls the dynamics.

## Relation to other ideas

- **[[Neural tangent kernel]]** is the object this page uses. The framework page states the limit of the kernel and the dynamics it implies; this page states when a network of finite width follows that dynamics all the way to zero training loss.
- **[[Lazy training]]** is the scaling under which the linearization is accurate. The width is one way to reach it, and the theorems here are the optimisation consequence: the parameters stay near their initialization and the kernel stays fixed.
- **[[Polyak-Lojasiewicz condition]]** is the general condition that gives a linear rate from a gradient inequality. The kernel's positive smallest eigenvalue supplies such an inequality on the training outputs, in the metric of the kernel matrix.
- **[[Spurious local minima]]** are avoided by the trajectory: from a random initialization at this width the loss reaches zero, the global minimum of the training objective. The theorem says nothing about the landscape, and the paper does not claim that a spurious local minimum does not exist.
- **[[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]]** states the rate eigenfunction by eigenfunction for a two-layer ReLU network in the lazy regime. It is the finer account of the same contraction: the residual component along an eigenfunction of the kernel decays at the rate of its eigenvalue.
