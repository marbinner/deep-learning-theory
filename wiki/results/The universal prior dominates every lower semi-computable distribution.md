---
type: result
summary: Every lower semi-computable sub-probability mass function on finite binary strings is bounded above by a constant multiple of the universal prior, with the constant exponential in the complexity of the function plus an additive constant.
rigor: proved
kind: theorem
provenance: published
source: "[[grunwald2004shannon]]"
locator: "Theorem 2.8"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Kolmogorov complexity]]"]
review: draft
---

Let $q$ be a lower semi-computable sub-probability mass function on the finite binary strings, computed by a program of finite length. Then for every finite binary string $s$,

$$q(s) < 2^{c_q} \, \mathrm{u}(s) ,$$

where $\mathrm{u}$ is the [[Universal prior|universal prior]] and $c_q$ is the length in bits of a shortest program that computes $q$, plus an absolute constant depending only on the reference universal prefix machine.

```quote
#### Theorem 2.8

Let $f$ represent a
lower semi-computable (sub-) probability distribution on the
natural numbers (equivalently, finite binary strings).
(This implies $K(f)<\infty$.)
Then, $2^{c_{f}}{\bf m}(x)>f(x)$ for all $x$, where $c_{f}=K(f)+O(1)$.
We call ${\bf m}$ a universal distribution.
```

> [!notation]
> - $q$ — a lower semi-computable sub-probability mass function on finite binary strings.
> - $c$ — the constant in the domination bound: the length in bits of a shortest program computing $q$ plus an absolute constant, written $c_q$ when its dependence on $q$ is displayed.

## Proof

The source states the theorem and refers to its reference [18] (the textbook of Li and Vitányi) for the proof; it does not reproduce the proof in this paper. It notes after the theorem that the kernel of the definition is a sub-probability mass function and that the lower semi-computable ones include every computable distribution.

## Remarks

- The source writes the distribution `f`, the string `x`, the universal distribution `{\bf m}(x)` and the constant `c_f = K(f) + O(1)`; here they are $q$, $s$, $\mathrm{u}(s)$ and $c_q$, with the complexity of the function written in words because the source's `K(f)` is the complexity of a function.
- The source calls $\mathrm{u}$ universal because it assigns at least as much probability to each object as every other lower semi-computable distribution up to a multiplicative factor, and is itself lower semi-computable (Section 2.2.4, paragraph after Theorem 2.8).
- The theorem is about lower semi-computable distributions; the source notes that statistical model classes such as all Bernoulli distributions with an arbitrary real parameter are not in this family, although the concrete parameter estimates considered are computable.
- The statement is mathematical and holds without any of the seven parts of a learning setup, so all are listed under `independent-of`.
