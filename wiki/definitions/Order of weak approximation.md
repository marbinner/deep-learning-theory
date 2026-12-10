---
type: definition
kind: property
summary: A stochastic differential equation is an order-alpha weak approximation of an iteration when the expectations of smooth functions of its solution are within a constant times the learning rate to the alpha of those of the iterates.
source: "[[li2017stochastic]]"
locator: "Definition 1"
review: draft
---

Let $\tilde\theta_t$ solve a stochastic differential equation and let $\theta_k$ be the iterates of a stochastic gradient algorithm with learning rate $\eta$, compared at time $t=k\eta$. The equation is an **order-$\alpha$ weak approximation** of the algorithm if, for every test function $h$ in the class $G$ of functions of polynomial growth, there is a constant $c$ independent of $\eta$ such that for all $k=0,1,\dots,\lfloor T/\eta\rfloor$,

$$\bigl|\mathbb{E}\,h(\tilde\theta_{k\eta})-\mathbb{E}\,h(\theta_k)\bigr|\le c\eta^{\alpha}.$$

It compares the distributions of the two processes, not their sample paths: a path of the equation need not stay near a path of the iteration.

> [!notation]
> - $G$ — the class of functions that grow at most polynomially: $h\in G$ when $|h(x)|$ is bounded by a polynomial in $\lVert x\rVert$.
> - $h$ — a test function in $G$.
> - $c$ — a constant independent of the learning rate.
> - $T$ — the terminal time of the comparison.
> - $\alpha$ — the order of the approximation, $1$ or $2$.

```quote
Let $0<\eta<1$, $T>0$ and set $N=\lfloor T/\eta\rfloor$. Let $G$ denote the set of functions of polynomial growth, i.e. $g\in G$ if there exists constants $K,\kappa>0$ such that $|g(x)|<K(1+|x|^{\kappa})$. We say that the SDE (5) is an order $\alpha$ weak approximation to the SGD (2) if for every $g\in G$, there exists $C>0$, independent of $\eta$, such that for all $k=0,1,\dots,N$,

$$|\mathbb{E}g(X_{k\eta})-\mathbb{E}g(x_{k})|<C\eta^{\alpha}.$$
```

## Remarks

- The source writes the test function as `g`, the class as `G` and the constant as `C`; the test function is $h$ here, because `g` is the stochastic gradient in this wiki, and the constant is $c$.
- A strong approximation, which compares sample paths, is a different and stronger property; the source's equation is not one, since the noise that drives it is independent of the noise of the iteration.
- The definition is for a fixed terminal time $T$ and a learning rate that goes to zero. The constant may depend on $T$ and on the objective.
