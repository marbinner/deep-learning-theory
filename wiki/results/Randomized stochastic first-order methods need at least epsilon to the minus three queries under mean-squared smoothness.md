---
type: result
summary: Randomized stochastic first-order methods with bounded-variance and mean-squared-smooth gradients need at least order Delta Ubar nu over epsilon cubed plus nu squared over epsilon squared queries.
rigor: proved
kind: theorem
provenance: published
source: "[[arjevani2023lower]]"
locator: "Theorem 3, Eq. (24)"
assumes: ["[[Randomized stochastic first-order algorithm]]", "[[Bounded initial suboptimality of the training objective]]", "[[Bounded variance of the stochastic gradient]]", "[[Mean-squared smoothness of the stochastic gradient]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Epsilon-stationary point]]", "[[Oracle query complexity]]"]
quantity: ["[[Oracle query complexity]]"]
about: ["[[Lower bounds for nonconvex optimization]]"]
review: draft
---

Let the training objective have [[Bounded initial suboptimality of the training objective|initial suboptimality at most $\Delta$]], and let the oracle be unbiased with variance at most $\nu^2$ ([[Bounded variance of the stochastic gradient]]) and satisfy [[Mean-squared smoothness of the stochastic gradient|mean-squared smoothness with constant $\bar U$]]. By Jensen's inequality the objective is then $\bar U$-smooth (Section 2 of [[arjevani2023lower]]). For every $Q \ge 1$ there are constants $c, c' > 0$ such that for every target accuracy

$$\varepsilon \le c' \sqrt{\bar U \Delta},$$

the worst-case [[Oracle query complexity|oracle query complexity]] of any [[Randomized stochastic first-order algorithm|randomized stochastic first-order algorithm]] is at least

$$c \left( \frac{\Delta \bar U \nu}{\varepsilon^3} + \frac{\nu^2}{\varepsilon^2} \right)$$

to find a point whose expected gradient norm is at most $\varepsilon$.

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

The source proves this in Section 4 and Appendix B using the same lifting from zero-respecting hard instances to randomized algorithms, with an additional construction that makes the stochastic gradients mean-squared smooth (Section 3.3 and Appendix B.4).

## Remarks

- The source writes the mean-squared smoothness constant `\bar{L}`, the variance bound `\sigma^2`, the parameter `x` and the objective `F`; the wiki writes $\bar U$, $\nu^2$, $\theta$ and $\mathcal{L}$. The bound of Theorem 3 for this setting is stated in terms of $\bar L$ alone: the source assumes the objective lies in the class with $\bar L$-smoothness, which any function admitting an $\bar L$-mean-squared smooth oracle satisfies by Jensen's inequality (Section 2).
- The two terms of the bound have different roles: $\Delta \bar U \nu / \varepsilon^3$ is the variance-reduction term and $\nu^2/\varepsilon^2$ is the statistical estimation term, which dominates when $\varepsilon$ is large relative to $\bar U \Delta/\nu$. The source states that for $Q=2$ the algorithms SPIDER and SNVRG attain the rate up to constants (Section 1), so the bound is tight for $Q \ge 2$.
- The source leaves open whether the $\varepsilon^{-3}$ rate is achievable with a single query $Q=1$ (Section 6). Its result does not extend to almost-surely smooth stochastic gradients or almost-surely bounded noise, which are also stated open.
