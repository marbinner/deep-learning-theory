---
type: definition
kind: object
summary: A gate whose input space is cut into regions by polynomial inequalities of bounded degree, and which is a polynomial of bounded degree on each region.
source: "[[telgarsky2016benefits]]"
locator: "Definition 4"
review: draft
axis: architecture
---

A gate is **$(\alpha,\beta)$-semi-algebraic** when it can be written as a finite sum of terms, each the product of a polynomial of degree at most $\beta$ in the inputs of the gate and of indicators $\mathbf{1}\{q \ge 0\}$ or $\mathbf{1}\{q < 0\}$ of at most $T$ polynomial inequalities $q$ of degree at most $\alpha$. The number of terms does not enter any of the bounds in which the class is used.

The class contains the ReLU gate, which is $(1,1)$-semi-algebraic, the maximization gate, every decision tree and every piecewise-polynomial gate with a bounded number of pieces. A network whose gates are all semi-algebraic is a **semi-algebraic network**.

```quote
A function $f:\mathbb{R}^{k}\to\mathbb{R}$ is $(t,\alpha,\beta)$-sa ($(t,\alpha,\beta)$-semi-algebraic)
if there exist $t$ polynomials $(q_{i})_{i=1}^{t}$ of degree $\leq\alpha$,
and $m$ triples $(U_{j},L_{j},p_{j})_{j=1}^{m}$ where $U_{j}$ and $L_{j}$ are subsets
of $[t]$ (where $[t]:=\{1,\ldots,t\}$) and $p_{j}$ is a polynomial of degree $\leq\beta$, such that

$$f(v)=\sum_{j=1}^{m}p_{j}(v)\left(\prod_{i\in L_{j}}\mathbf{1}[q_{i}(v)<0]\right)\left(\prod_{i\in U_{j}}\mathbf{1}[q_{i}(v)\geq 0]\right).$$
```

> [!notation]
> - $\alpha$ — the degree of the polynomial inequalities that cut out the regions of a semi-algebraic gate.
> - $\beta$ — the degree of the polynomial that a semi-algebraic gate computes on each region.
> - $T$ — the number of polynomial inequalities that cut out the regions of a semi-algebraic gate.
> - $q$ — a polynomial inequality that cuts out a region of a semi-algebraic gate.
> - $z$ — a real number.

## Remarks

- The source writes `t` for $T$, `\alpha` and `\beta` for the two degrees, and `m` for the number of terms, and its definition is for a function of several real variables. The name of the class is the source's; it is not the semi-algebraic sets of real algebraic geometry, as the source notes.
- The parameter $T$ is kept because the bounds on the width of a shallow network are stated in terms of it: a gate with more polynomial inequalities makes a shallower network more expressive, and the width bound divides by $T$.
- The ReLU gate, the map $z \mapsto \max\{0, z\}$, is $(1,1)$-semi-algebraic with $T = 1$, and a gate $x \mapsto \varphi(\langle w, x\rangle + b)$ with $\varphi$ piecewise polynomial is $(1,\beta)$-semi-algebraic, with $T$ the number of breakpoints of $\varphi$ and $\beta$ the degree of its pieces, which is the reason the separation proved for this class applies to ReLU networks.
