---
type: assumption
aliases: [Low-degree polynomial target on a low-dimensional subspace]
summary: The target is a polynomial of degree p that depends on the input only through r relevant directions.
axis: target
source: "[[damian2022neural]]"
locator: "Assumption 1"
review: draft
---

The target function $f^\star$ is a polynomial of degree $p_1$ that depends on the input $x \in \mathbb{R}^d$ only through $r$ linearly independent directions: there is a function $g : \mathbb{R}^r \to \mathbb{R}$ and linearly independent vectors $w_1, \dots, w_r$ with

$$f^\star(x) = g(\langle x, w_1 \rangle, \dots, \langle x, w_r \rangle).$$

The span $S^\star$ of $w_1, \dots, w_r$ is the principal subspace of the target.

```quote
There exists a function $g:\mathbb{R}^{r}\to\mathbb{R}$ and linearly independent vectors $u_{1},\ldots,u_{r}$ such that for all $x\in\mathbb{R}^{d}$, [...] $f^{\star}(x)=g(\langle x,u_{1}\rangle,\ldots,\langle x,u_{r}\rangle).$ We will call $S^{\star}:=\spn(u_{1},\ldots,u_{r})$ the principal subspace of $f^{\star}$.
```

> [!notation]
> - $p_1$ — the degree of the target polynomial. Here $p_1$ is a degree, not the number of parameters.
> - $r$ — the number of relevant directions of the target.
> - $g$ — the link function of the target, a function of the $r$ relevant directions.
> - $w_1$ — the first relevant direction of the target; $w_1, \dots, w_r$ are the $r$ relevant directions.
> - $S^\star$ — the principal subspace of the target, the span of its $r$ relevant directions.
> - $\tau$ — the tolerance of a correlational statistical query learner in the lower bound of Theorem 2.
> - $q$ — the number of queries of a correlational statistical query learner. Here $q$ counts queries, not neurons.

## Remarks

- A degree-$p_1$ polynomial in $d$ variables spans a space of dimension $\Theta(d^{p_1})$, so learning an arbitrary one needs $n \gtrsim d^{p_1}$ samples; the low-dimensional structure is what lets a network that learns features do better.
- [[damian2022neural]] pairs it with a non-degeneracy condition — that the expected Hessian of the target has rank exactly $r$ — and proves that without it there is a class of single-index degree-$p_1$ polynomials no correlational statistical query learner can learn at tolerance $\tau \le \log^{p_1/4}(qd)/d^{p_1/4}$ (Theorem 2); the source argues heuristically, with $\tau \approx 1/\sqrt{n}$, that this rules out learning below $n \gtrsim d^{p_1/2}$ samples for polynomial-size gradient-trained networks, and says the argument is only a heuristic because concentration errors are random rather than adversarial.
- It is the target of [[Gradient descent on a two-layer network learns a low-degree polynomial target]].