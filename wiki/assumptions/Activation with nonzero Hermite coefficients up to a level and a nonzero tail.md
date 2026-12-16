---
type: assumption
summary: The activation has polynomial growth, a nonzero Hermite coefficient at every degree up to a level, and a nonzero part above that level.
axis: architecture
source: "[[hu2024asymptotics]]"
locator: "Assumption 1"
review: draft
---

Let the activation $\varphi : \mathbb{R} \to \mathbb{R}$ of the [[Random features model (definition)|random features model]] have polynomial growth, nonzero Hermite coefficients up to an integer level $s$, and a nonzero part above degree $s$. Explicitly, for every integer $j \ge 0$ define

$$\mu_j = \mathbb{E}[\varphi(G)\operatorname{He}_j(G)], \qquad \mu_{>j}^2 = \mathbb{E}[\varphi(G)^2] - \sum_{i=0}^{j} \mu_i^2,$$

where $G$ is a standard normal random variable and $\operatorname{He}_j$ is the $j$-th normalized Hermite polynomial. At the level $s$:

- there is a constant $A_\varphi > 0$ such that $\lvert \varphi(z) \rvert \le A_\varphi(1 + \lvert z \rvert)^{A_\varphi}$ for every real $z$;
- $\mu_j \ne 0$ for $j = 0, \dots, s$;
- $\mu_{>s}^2 > 0$, which says that $\varphi$ is not a polynomial of degree $s$.

The first two conditions make the random features span the polynomials of degree up to $s$; the third makes the activation have a part above degree $s$, which acts as an implicit ridge penalty.

> [!notation]
> - $\mu_j$ — the $j$-th Hermite coefficient of the activation, the expectation of $\varphi(G)$ times the normalized $j$-th Hermite polynomial; $\mu_{>j}$ is the size of the part above degree $j$, the square root of the expectation of the square minus the squares of the coefficients up to degree $j$.
> - $\operatorname{He}_j$ — the $j$-th normalized Hermite polynomial.
> - $G$ — a standard normal random variable.
> - $s$ — the level: the integer at which the deterministic low-degree part of the target ends and the Hermite expansion of the activation is cut.
> - $A_\varphi$ — a positive constant independent of the dimension, in the polynomial growth bound.
> - $z$ — a real argument of the activation.

```quote
Let $\sigma:\mathbb{R}\to\mathbb{R}$ be an activation function. For all $k\in\mathbb{Z}_{\geq 0}$, define

$$\mu_{k}:=\mu_{k}(\sigma)=\mathbb{E}[\sigma(G){\rm He}_{k}(G)]\,,\qquad\mu_{>k}^{2}:=\mu_{>k}(\sigma)^{2}=\mathbb{E}[\sigma(G)^{2}]-\sum_{j=0}^{k}\mu_{j}^{2}\,,$$

where the expectation is with respect to $G\sim{\sf N}(0,1)$ and ${\rm He}_{k}$ is the degree-$k$ normalized Hermite polynomial (i.e., $\mathbb{E}_{G}[{\rm He}_{k}(G){\rm He}_{l}(G)]=\delta_{kl}$). [...] We assume that the following hold.

- (a)

There exists a constant $C>0$ such that $|\sigma(x)|\leq C(1+|x|)^{C}$ for all $x\in\mathbb{R}$.

- (b)

For $k=0,\ldots,\ell$, we have $\mu_{k}\neq 0$.

- (c)

We have $\mu_{>\ell}^{2}>0$, meaning that $\sigma$ is not a polynomial of degree $\ell$.
```

## Remarks

- The source states the condition at a level `\ell`; this note writes $s$, because $\ell$ is the loss in this wiki's notation ([[Notation for losses and risks]]). The source writes the activation as $\sigma$ and its Hermite degree index as `k`; this note writes $\varphi$ and $j$.
- The source notes that a sigmoid or a shifted ReLU with a nonzero shift satisfies the condition at every level, while the unshifted ReLU does not because its odd Hermite coefficients from degree three on vanish (Assumption 1 and its footnote 1).
- The condition is close in role to [[Activation with non-zero Hermite coefficients up to the resolved degree]]: both require non-vanishing Hermite coefficients up to the degree the sizes resolve and a part above it so that the high-degree part acts as a ridge penalty. That condition requires Gaussian-subordinated growth and rules out low-degree polynomials; this one requires polynomial growth and fixes the level in advance.
