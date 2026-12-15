---
type: definition
kind: procedure
aliases: [RSG]
summary: Stochastic gradient descent that returns one iterate drawn from its trajectory with a prescribed probability distribution over a random output index.
axis: algorithm
source: "[[ghadimi2013stochastic]]"
locator: "Section 2.1"
review: draft
---

The **randomized stochastic gradient method** (RSG) takes as inputs an initial point $\theta_0$, an iteration limit $N$, step sizes $\eta_1, \dots, \eta_N$, and a probability mass function $P_J$ supported on $\{0, \dots, N-1\}$. It draws an index $J$ from $P_J$ independently of the gradient noise, takes the steps of [[Stochastic gradient descent (definition)|stochastic gradient descent]]

$$\theta_k = \theta_{k-1} - \eta_k g_{k-1}, \qquad k = 1, \dots, N,$$

and returns the iterate $\theta_J$.

In Theorem 1 and the statements on this page that use the method, the step sizes satisfy $\eta_k < 2/U$ and the probability mass function is chosen proportional to

$$\mathbb{P}(J = k) \propto 2\eta_{k+1} - U \eta_{k+1}^2 ,$$

where $U$ is the constant of [[Lipschitz gradient of the training objective|Lipschitz smoothness]] of the objective.

```quote
A randomized stochastic gradient (RSG) method

-

Input: Initial point $x_{1}$,
iteration limit $N$, stepsizes $\{\gamma_{k}\}_{k\geq 1}$
and probability mass function $P_{R}(\cdot)$ supported on $\{1,\ldots,N\}$.

-

Step $0$. Let $R$ be a random variable with probability mass function $P_{R}$.

-

Step $k=1,\ldots,R$.
Call the stochastic first-order oracle for computing $G(x_{k},\xi_{k})$ and
set

$$x_{k+1}=x_{k}-\gamma_{k}G(x_{k},\xi_{k}).$$

(2.2)

-

Output $x_{R}$.
```

> [!notation]
> - $J$ — the random index of the returned iterate, drawn from $\{0, 1, \dots, N-1\}$.
> - $N$ — the number of iterations of the method, the iteration limit.
> - $P_J$ — the probability mass function of the returned index $J$ on $\{0, \dots, N-1\}$.

## Remarks

- The source writes the initial point `x_1`, the iterates `x_k`, the step sizes `γ_k`, the stochastic gradient `G(x_k, ξ_k)` and the random index `R`. This note writes $\theta_0$ for the initial point, so that the source's $x_k$ is $\theta_{k-1}$ and its output $x_R$ is $\theta_J$ with $J = R - 1$. The source states the choice of the step-size-weighted probability in its Theorem 1, not in the description of the method; it describes the method as stopping at the random index $R$ and notes the equivalent view of running $N$ iterations and randomly choosing $x_R$ from the trajectory.
- The method is a randomized output rule on top of ordinary stochastic gradient descent: the iteration is that of [[Stochastic gradient descent (definition)]], and the randomness of $J$ decides which iterate is reported. The source motivates it by saying that the exact gradient norm cannot be computed cheaply, so the reported point is drawn from the trajectory instead.
- For a constant step size $\eta_k = \eta$ the weights $2\eta - U\eta^2$ are all equal, and $J$ is uniform on $\{0, \dots, N-1\}$; the source notes this after its Corollary 2.
