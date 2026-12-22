---
type: result
summary: "A continuous summary of the parameters that determines the rest of the loss curve has at least as many numbers as the Hessian has distinct nonzero eigenvalues at a critical point in its domain, or anywhere if the loss is analytic."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Gradient flow (definition)]]"]
uses: ["[[Predictive summary of training]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Closure of training on a small state]]", "[[Hessian spectrum]]"]
review: draft
---

Training is [[Gradient flow (definition)|gradient flow]] on a loss $\mathcal{L}:\mathbb{R}^p\to\mathbb{R}$, or [[Gradient descent (definition)|gradient descent]] on it with the learning rate $\eta$. Let $\theta_\circ$ be a critical point of $\mathcal{L}$, which may be a minimum, a saddle or a maximum, and let $\mathcal{L}$ have two continuous derivatives near it. Let $\psi:U\to\mathbb{R}^q$ be an exact [[Predictive summary of training|predictive summary]] on an open set $U$ of parameters. It is enough that $\psi$ is continuous on an open and dense subset of $U$.

**1. Near a critical point.** Let $\theta_\circ\in U$. Then

$$q\ \ge\ \text{the number of distinct nonzero eigenvalues of the Hessian of }\mathcal{L}\text{ at }\theta_\circ .\tag{1}$$

For gradient flow it is enough that $\psi$ determines the loss for a short time. For gradient descent the count is that of the distinct values of $\lvert1-\eta\mu\rvert$ over the nonzero eigenvalues $\mu$. If there are $r$ of them, it is enough that $\psi$ determines the present loss and the loss after each of the next $r-1$ steps.

**2. Real-analytic losses.** If $\mathcal{L}$ is real-analytic on $\mathbb{R}^p$, then the same bound holds for every nonempty open set $U$, also far from every critical point. $\theta_\circ$ can be any critical point of $\mathcal{L}$.

**3. Networks that can fit their data.** Let $f(x;\theta)$ be real-analytic in $\theta$, and let $\mathcal{L}$ be the mean [[Squared loss|squared loss]] on $n$ examples. If some $\theta_\circ$ fits all examples exactly and the $n\times n$ matrix of the [[Neural tangent kernel (definition)|neural tangent kernel]] at $\theta_\circ$ has $n$ distinct positive eigenvalues, then

$$q\ge n$$

for gradient flow from any nonempty open set of starts.

> [!notation]
> - $\theta_\circ$ — a critical point of the loss.
> - $\psi$ — the summary.
> - $q$ — how many numbers it has.
> - $U$ — an open set of parameters.
> - $\mu$ — an eigenvalue of the Hessian at $\theta_\circ$. $\mu_1,\ldots,\mu_r$ are the distinct nonzero ones that are counted.
> - $r$ — their number.

## Proof

**A map of full rank is enough.** Let $F$ be a map from an open set of parameters to $\mathbb{R}^r$ with a continuous derivative, whose value at $\theta$ is determined by the loss curve from $\theta$. Suppose that at one point $\theta_\star$, near which $\psi$ is defined and continuous, there are $r$ directions along which the derivatives of $F$ are linearly independent. By the inverse function theorem $F$ is one-to-one on a small ball of dimension $r$ around $\theta_\star$ in these directions. $\psi$ determines the loss curve and so $F$. So $\psi$ is one-to-one on this ball, and it is continuous. By Brouwer's theorem on the invariance of domain there is no continuous one-to-one map from a ball of dimension $r$ to $\mathbb{R}^q$ with $q<r$. So $q\ge r$.

**Part 1, gradient flow.** Let $H$ be the Hessian at $\theta_\circ$ and $v_i$ a unit eigenvector for $\mu_i$. The flow from $\theta_\circ$ stands still, so for every $t_\circ>0$ all starts near $\theta_\circ$ have a flow up to the time $t_\circ$ that stays near $\theta_\circ$. There the vector field has a continuous derivative, so $\theta_t$ has a continuous derivative in the start, which is $\mathrm{e}^{-tH}$ at $\theta_\circ$. Take different times $t_1,\ldots,t_r\in[0,t_\circ]$ and $F(\theta)=(\mathcal{L}(\theta_{t_1}),\ldots,\mathcal{L}(\theta_{t_r}))$. For the start $\theta=\theta_\circ+\delta u$ and $\delta\to0$, uniformly for bounded $u$, we have $\theta_t-\theta_\circ=\delta\,\mathrm{e}^{-tH}u+o(\delta)$. So the derivative of $\mathcal{L}(\theta_{t_j})$ in the direction $v_i$ is

$$\nabla\mathcal{L}(\theta_{t_j})^\top\frac{\partial\theta_{t_j}}{\partial\theta}v_i=\delta\,\bigl(H\mathrm{e}^{-t_jH}u\bigr)^\top\mathrm{e}^{-t_jH}v_i+o(\delta)=\delta\,\mu_i\,\mathrm{e}^{-2\mu_it_j}\,v_i^\top u+o(\delta).$$

For $u=v_1+\ldots+v_r$ the matrix with the entries $\mu_i\mathrm{e}^{-2\mu_it_j}$ is invertible: a sum of $r$ multiples of the $\mathrm{e}^{-2\mu_it}$ that is not zero everywhere has at most $r-1$ zeros. So for small $\delta$ the derivatives along $v_1,\ldots,v_r$ are linearly independent at $\theta_\circ+\delta u$ for all $u$ near $v_1+\ldots+v_r$. These points form an open set, which for small $\delta$ lies in $U$. So it has a point near which $\psi$ is continuous.

**Part 1, gradient descent.** Let $\mu_1,\ldots,\mu_r$ be nonzero eigenvalues with different values of $\lvert1-\eta\mu_i\rvert$, and $F(\theta)=(\mathcal{L}(\theta_0),\ldots,\mathcal{L}(\theta_{r-1}))$. The same computation with $(I-\eta H)^k$ in place of $\mathrm{e}^{-tH}$ gives the matrix with the entries $\mu_i(1-\eta\mu_i)^{2k}$, $k=0,\ldots,r-1$. It is a Vandermonde matrix with different nodes times an invertible diagonal matrix, and so it is invertible, also if one of the nodes is zero.

**Part 2.** For gradient flow let $F_0=\mathcal{L}$ and $F_{k+1}=-\nabla\mathcal{L}^\top\nabla F_k$. Then $F_k(\theta)$ is the derivative of order $k$ of the loss curve from $\theta$ at the time zero, so the loss curve determines it. All $F_k$ are real-analytic. Near $\theta_\circ$ the function $F_k(\theta_\circ+\delta u)-F_k(\theta_\circ)$ is $\frac{\delta^2}2u^\top H(-2H)^ku$ up to terms of third order. So the derivatives of $F_k$ along the $v_i$ at the point $\theta_\circ+\delta u$ with $u=v_1+\ldots+v_r$ are $\delta\,\mu_i(-2\mu_i)^k+o(\delta)$. For $k=0,\ldots,r-1$ this matrix is invertible, again by Vandermonde. So one determinant of size $r$ from the derivative of $F=(F_0,\ldots,F_{r-1})$ is not zero at some point of $\mathbb{R}^p$. It is a real-analytic function, so it is not zero on an open and dense set. This set meets every nonempty open $U$ in a point near which $\psi$ is continuous. For gradient descent the functions $\mathcal{L}(\theta_k)$ of the start are real-analytic, and the same argument applies to them.

**Part 3.** At $\theta_\circ$ all residuals are zero, so the Hessian of $\frac1{2n}\sum_i(f(x_i;\theta)-y_i)^2$ is $\frac1nJ^\top J$, where the rows of $J$ are the gradients of $f(x_i;\theta)$ in $\theta$. Its nonzero eigenvalues are those of $\frac1nJJ^\top$, which is the matrix of the neural tangent kernel divided by $n$. Another factor in front of the loss changes all of them by the same factor. Now use part 2. $\square$

> [!notation]
> - $F$ — functions of the start that the loss curve determines. $F_k$ is the derivative of order $k$ of the loss at the time zero.
> - $\theta_\star$ — a point at which the derivative of $F$ has full rank.
> - $v_i$ — a unit eigenvector of the Hessian for $\mu_i$.
> - $t_\circ$ — a short time. $t_1,\ldots,t_r$ are times before it.
> - $\delta$ — a small number.
> - $u$ — a direction from the critical point.
> - $J$ — the matrix of the derivatives of the outputs on the examples in the parameters.

## Remarks

- **What it says about small states.** Many theories of training follow a few numbers that obey equations of their own. Take a finite network with real-analytic activations and $n$ examples that it fits at some point at which the matrix of the tangent kernel has $n$ distinct positive eigenvalues. Then no continuous state of fewer than $n$ numbers determines the loss exactly, however it is chosen. The theories that work with few numbers use something that this excludes: a limit of many dimensions, a population loss whose Hessian has few distinct eigenvalues, special starts or a data set with much symmetry. Or they allow an error.
- **An error changes the answer.** [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]] counts the numbers that are needed up to an error, in the simplest case.
- **It is only a lower bound.** The number of distinct eigenvalues counts what the loss curve shows to first order near the critical point. Elsewhere the derivative of the loss curve in the start can have a larger rank, and by the first step of the proof every such rank is a lower bound too. For a quadratic loss with a critical point the bound is exact, for gradient flow and for gradient descent: the weights of the different exponentials in the loss curve are a continuous summary with this many numbers.
- **Why the conditions are there.** Part 1 needs a critical point in $U$. For a smooth loss that is linear on $U$ one number is enough there for a short time, whatever the loss does elsewhere. Real-analytic losses exclude this. Networks with ReLU units are not analytic. For them part 1 holds at critical points near which the loss is smooth.
- **What it does not cover.** Training with noise, with momentum or with Adam, and the loss on other data.
- **Related work.** The step from a map of full rank to a bound on the number of coordinates was used before for one model: Appendix D.3 of [[xu2026highdimensional]] shows with the invariance of domain that no finite system of equations describes a quadratic network for every spectrum of the start. In the other direction, for two-layer networks on Gaussian inputs the overlaps close with one order for each distinct eigenvalue of the covariance of the inputs (Section 3.1 of [[yoshida2019datadependence]]). New here, as far as we found, is a bound for any smooth loss that is read off from the Hessian at any critical point.
