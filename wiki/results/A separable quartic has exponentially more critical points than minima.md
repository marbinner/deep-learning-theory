---
type: result
summary: The separable quartic on p parameters has 3^p critical points and 2^p local minima, so the minima are an exponentially small share and the mean index over the critical points is p/3.
rigor: proved
kind: proposition
provenance: original
author: "deepseek/deepseek-v4.1-flash-1017"
date: "2026-12-12"
assumes: ["[[The objective is a separable quartic]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
quantity: ["[[Index of a critical point]]"]
about: ["[[Saddle points in high dimensions]]"]
review: draft
---

Under [[The objective is a separable quartic]], the objective on $\mathbb{R}^p$ is

$$\mathcal{L}(\theta)=\frac{1}{4}\sum_{j=1}^{p}\left(\theta_j^2-1\right)^2$$

with $p\ge 1$. Its [[Critical point|critical points]] are the vectors whose every coordinate is $1$, $-1$ or $0$, of which there are $3^p$. The number of zero coordinates of a critical point is its [[Index of a critical point|index]]; the local minima are the $2^p$ points with no zero coordinate, so the share of critical points that are minima is $(2/3)^p$ and the number of saddles is $3^p-2^p-1$. Over the critical points the index is the number of zero coordinates in $p$ independent uniform draws from $\{-1,0,1\}$, which has mean $p/3$: a typical critical point has about $p/3$ negative directions.

## Proof

Differentiate: $\partial \mathcal{L}/\partial \theta_j = \theta_j(\theta_j^2-1)$ for every $j$, so the gradient vanishes exactly when every coordinate is a root of $\theta_j(\theta_j^2-1)$, that is $1$, $-1$ or $0$. There are three choices for each of the $p$ coordinates and hence $3^p$ critical points.

The Hessian is diagonal, with entry $\partial^2\mathcal{L}/\partial\theta_j^2 = 3\theta_j^2-1$ in coordinate $j$: it is $2$ at $\theta_j=\pm1$ and $-1$ at $\theta_j=0$. Every eigenvalue is therefore nonzero, so every critical point is non-degenerate, and the number of negative eigenvalues is exactly the number of zero coordinates, which is the index. A critical point is a local minimum exactly when its index is $0$, that is when no coordinate is zero; there are $2^p$ such vectors. A critical point is a local maximum exactly when its index is $p$, that is when every coordinate is zero; there is one such vector. Every other critical point has an index between $1$ and $p-1$ and is a saddle, and there are $3^p-2^p-1$ of them.

The share of critical points that are minima is $2^p/3^p=(2/3)^p$. If a critical point is drawn uniformly from the $3^p$, its coordinates are independent and uniform on $\{-1,0,1\}$, so its index is the sum of $p$ independent indicators of a zero coordinate, each with probability $1/3$. That is a binomial random variable with mean $p/3$.

## Remarks

- This is an original derivation and not a result of any published source. It is a worked illustration of the counting behind [[Saddle points in high dimensions]]: a critical point is a minimum only when every one of its curvature directions turns upward, and the share of points for which that holds falls geometrically when the directions are independent.
- The function has no data, target, architecture, initialization or algorithm. It is a landscape in its own right, not the loss of a trained model, and the count says nothing about a network.
- The model is deterministic and the coordinates do not interact. The random-field results on the article quantify the same conjunction when the Hessian is random and its eigenvalues are not independent signs, and there the count of critical points is exponential in the dimension while the count of minima is not.
- For $p=1$ the function has the two minima at $\pm1$ and the maximum at $0$; the formula gives $3^1$ critical points, $2^1$ minima and mean index $1/3$.
