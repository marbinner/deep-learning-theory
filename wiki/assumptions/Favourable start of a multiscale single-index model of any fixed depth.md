---
type: assumption
summary: Every initial overlap of the student is at least a constant over the square root of the patch size, and the filters of student and target are spread over their coordinates and have small mixed moments.
axis: initialization
source: "[[bruna2026multiscale]]"
locator: "Theorem 6.1, Eqs. (248) and (249), and Definition 6.2"
models: ["[[Multiscale single-index model]]"]
review: draft
---

A [[Student with the levels and activations of a multiscale single-index target]] with a fixed number $L$ of levels starts with overlaps

$$\rho_{l,0} \ge a\, s^{-1/2}, \qquad l = 1, \dots, L,$$

for a constant $a > 0$ that does not depend on the patch size $s$. At every level the student's and the planted filter also have no large entry, at most of the order of $\sqrt{\log(s)/s}$, and their mixed moments, the sums over the entries of a power of the one filter times a power of the other, are, from order three up to a fixed order, bounded by a constant times the overlap and a power of $s$ that depends on the order.

> [!notation]
> - $a$ — the lower bound on the initial overlaps, in units of $s^{-1/2}$.

```quote
Assume the initialization satisfies the favorable basin conditions

$$m_{j}(0)=\left\langle{\tilde{\theta}}_{j,0},\theta_{j}\right\rangle\geq ad^{-1/2},\qquad j=1,\ldots,K,$$ (248)

[...]

For uniform iid initialization these estimates hold with constant probability at the natural starting scale $m_{r}\asymp d^{-1/2}$ [...]
```

## Remarks

- A uniform start satisfies the condition with a probability that does not depend on $s$, once the overlaps have the right signs (Corollary 6.22 of the source).
- Each overlap of a uniform start is positive with probability one half, independently of the others, so all $L$ of them are positive with probability $2^{-L}$. The source removes this factor in its simulations by flipping the filters of the student until every overlap is positive. Even so, training on the correlation loss succeeds there in all runs with two and three levels, and in about half of the runs with four (Section 7 and Table 1).
