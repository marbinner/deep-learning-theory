---
type: result
summary: Any randomized stochastic first-order method with an unbiased bounded-variance gradient oracle on a smooth nonconvex objective needs at least order Delta U nu squared epsilon to the minus four queries.
rigor: proved
kind: theorem
provenance: published
source: "[[arjevani2023lower]]"
locator: "Theorem 3, Eq. (23)"
assumes: ["[[Randomized stochastic first-order algorithm]]", "[[Bounded initial suboptimality of the training objective]]", "[[Lipschitz gradient of the training objective]]", "[[Bounded variance of the stochastic gradient]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Epsilon-stationary point]]", "[[Oracle query complexity]]"]
quantity: ["[[Oracle query complexity]]"]
about: ["[[Lower bounds for nonconvex optimization]]"]
review: draft
---

Let the training objective have [[Bounded initial suboptimality of the training objective|initial suboptimality at most $\Delta$]] and [[Lipschitz gradient of the training objective|gradient Lipschitz with constant $U$]]. Let the [[Randomized stochastic first-order algorithm|randomized stochastic first-order algorithm]] query an [[Bounded variance of the stochastic gradient|unbiased stochastic gradient with variance at most $\nu^2$]] and let it make $Q \ge 1$ simultaneous queries per round. Then there are constants $c, c' > 0$ such that for every target accuracy

$$\varepsilon \le c' \sqrt{U \Delta},$$

the worst-case [[Oracle query complexity|oracle query complexity]] is at least

$$c \, \frac{\Delta U \nu^2}{\varepsilon^4}$$

to find a point whose expected gradient norm is at most $\varepsilon$. The bound holds for every $Q \ge 1$ and for randomized algorithms of any form that satisfy the oracle protocol.

```quote
There exist numerical constants $c,c^{\prime}>0$ such that for all $L,\Delta,\sigma^{2}>0$
and
$\epsilon\leq c^{\prime}\sqrt{L\Delta}$,

$$\mathfrak{m}_{\epsilon}^{\mathsf{rand}}(K,\Delta,L,\sigma^{2})\geq c\cdot\frac{\Delta L\sigma^{2}}{\epsilon^{4}},$$

(23)

and for all $\bar{L}>0$ and $\epsilon\leq c^{\prime}\sqrt{\bar{L}\Delta}$, we have

$$\bar{\mathfrak{m}}_{\epsilon}^{\mathsf{rand}}(K,\Delta,\bar{L},\sigma^{2})\geq c\cdot\left(\frac{\Delta\bar{L}\sigma}{\epsilon^{3}}+\frac{\sigma^{2}}{\epsilon^{2}}\right).$$

(24)
```

> [!notation]
> - $c, c'$ — positive numerical constants of the lower bound, independent of the dimension, the smoothness constants and the target accuracy.

## Proof

The source proves Theorem 3 in Section 4 and Appendix B by lifting a hard distribution over functions from the zero-respecting construction of Section 3 to all randomized algorithms; the dimension of the hard instances is polynomial in the parameters and in $Q$ (Theorem 3 and the paragraph after it).

## Remarks

- The source writes the Lipschitz constant `L`, the variance bound `\sigma^2`, the parameter `x`, the initial point `x^{(0)}` and the objective `F`; the wiki writes $U$, $\nu^2$, $\theta$ and $\mathcal{L}$. The source's distributional complexity is the quantity called [[Oracle query complexity|oracle query complexity]] here, and a lower bound on it implies the minimax lower bound stated in Section 2 of the source.
- The rate $\varepsilon^{-4}$ is attained by stochastic gradient descent up to constants (Section 1.1), so the lower bound is tight in the bounded-variance model. The gradient-estimator extension of the form $\nabla_x f(x,z)$ is Proposition 1 (Section 5.1) and holds for Theorem 3; an active-oracle extension is proved for the zero-respecting $\varepsilon^{-4}$ bound of Theorem 1 (Proposition 2, Section 5.2), while the source leaves a randomized active-oracle extension and the extensions to almost-surely bounded noise or almost-surely smooth stochastic gradients open (Sections 5.2 and 6).
- The condition on $\varepsilon$ restricts attention to small target accuracy relative to the smoothness and initial gap; the source notes that for $\varepsilon > c'\sqrt{U\Delta}$ the gradient at the initial point has norm $O(\varepsilon)$ for every function in the class, so an $\varepsilon$-stationary point is trivial to find (Section 3.2).
