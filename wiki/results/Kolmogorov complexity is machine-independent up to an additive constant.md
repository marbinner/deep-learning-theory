---
type: result
summary: Any two reference universal prefix machines give Kolmogorov complexities that differ by at most a constant depending only on the two machines, independent of the string.
rigor: proved
kind: proposition
provenance: published
source: "[[grunwald2004shannon]]"
locator: "Section 2.2.1, paragraph after the definition, and Section 2.2.2"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Kolmogorov complexity]]"]
review: draft
---

Let $U$ and $U'$ be two reference universal prefix machines, with complexities $C_U(s)$ and $C_{U'}(s)$ defined as in [[Kolmogorov complexity (definition)]]. Then there is a constant $c_{U,U'}$, depending only on $U$ and $U'$, such that for every finite binary string $s$,

$$\lvert C_U(s) - C_{U'}(s) \rvert \le c_{U,U'} .$$

The constant is bounded by twice the sum of the lengths in bits of two compilers, one that translates a program for the first machine into a program for the second and one in the reverse direction. In the source's LISP and Java illustration ([[grunwald2004shannon]], Section 2.2.2), the Java-to-LISP compiler has length `l(P)` in bits and the LISP-to-Java compiler has length `l(L)`, and the source writes `K_LISP(x) <= K_Java(x) + 2l(P)` and `K_Java(x) <= K_LISP(x) + 2l(L)`, so the difference is at most `2l(P)+2l(L)`.

```quote
Though defined in terms of a
particular machine model, the Kolmogorov complexity
is machine-independent up to an additive
constant
and acquires an asymptotically universal and absolute character
through Church’s thesis, from the ability of universal machines to
simulate one another and execute any effective process.
```

> [!notation]
> - $c$ — the additive constant in the invariance of Kolmogorov complexity: a number of bits depending only on the two reference machines.

## Proof

The source states machine independence after Definition 2.6 and illustrates it for two programming languages in Section 2.2.2: a compiler written in one language translates each program of the other with an overhead that depends only on the compiler, and a compiler in the reverse direction gives an inequality each way. Adding the two inequalities gives a constant depending only on the two machines. The survey states the general claim for universal prefix machines and refers to universal machines simulating one another.

## Remarks

- The source proves the illustration for LISP and Java with compilers between them and says all measures of descriptive complexity coincide up to a fixed additive constant; it does not name a theorem for universal prefix machines in Definition 2.6 but states the consequence in the paragraph after it.
- The constant $c_{U,U'}$ depends on the two machines and not on the string, so Kolmogorov complexity is well defined for asymptotic statements and for comparisons up to additive constants.
- The result holds for every finite binary string and involves no data, model, loss, algorithm or scaling regime, so the seven parts of a learning setup are all listed under `independent-of`.
