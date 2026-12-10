---
type: definition
kind: object
summary: A straight-line program whose variables are vectors that are asymptotically Gaussian, images of them under coordinatewise nonlinearities, and random Gaussian matrices.
source: "[[yang2019tensor]]"
locator: "Definition 4.1"
review: draft
---

A **Netsor program** is a straight-line program over variables of three types. A **G-var** is a vector that the program treats as asymptotically Gaussian; an **H-var** is a vector obtained from G-vars by a coordinatewise nonlinearity; an **A-var** is a matrix with independent Gaussian entries. The program starts from input G-vars and A-vars, and introduces every further variable by one of three rules:

- **MatMul**: if $A$ is an A-var of size $m_1 \times m_2$ and $u$ is an H-var of dimension $m_2$, then $A u$ is a G-var of dimension $m_1$.
- **LinComb**: if $u^1, \dots, u^k$ are G-vars of one dimension and $a_1, \dots, a_k$ are real constants, then $\sum_{i=1}^{k} a_i u^i$ is a G-var of that dimension.
- **Nonlin**: if $u^1, \dots, u^k$ are G-vars of one dimension and $\varphi:\mathbb{R}^{k}\to\mathbb{R}$ is a function, then $\varphi(u^1, \dots, u^k)$, applied coordinatewise, is an H-var of that dimension.

The output of the program is a tuple of normalized inner products of the form $v^\top u / \sqrt{m}$, with $v$ an input G-var used nowhere else, possibly repeated across the tuple, and $u$ an H-var.

> [!notation]
> - $A$ — an A-var: a matrix with independent Gaussian entries.
> - $u$ — a vector of the program; $u^i$ is the $i$-th of a set of G-vars of one dimension.
> - $a_i$ — the coefficient of the $i$-th G-var in a linear combination.
> - $v$ — the weight vector of the output layer, an input G-var used only in the output.

```quote
Netsor programs are straight-line programs, where each variable follows one of three types, $\mathsf{G},\mathsf{H}$, or $\mathsf{A}$ (such variables are called G-vars, H-vars, and A-vars), and after input variables, new variables can be introduced by one of the rules MatMul, LinComb, Nonlin to be discussed shortly. $\mathsf{G}$ and $\mathsf{H}$ are vector types and $\mathsf{A}$ is a matrix type; intuitively, G-vars should be thought of as vectors that are asymptotically Gaussian, H-vars are images of G-vars by coordinatewise nonlinearities, and A-vars are random matrices with iid Gaussian entries.
```

## Remarks

- The source calls the language Netsor. It says that Netsor is a specific kind of tensor program, and that Appendix E describes other variants of the same semantics: Netsor$^{-}$ without the LinComb rule, and Netsor$\circ$ whose nonlinearities may take H-vars (Definition E.1, Definition E.4).
- Netsor$^{+}$ adds the rule Nonlin$^{+}$, in which the nonlinearity may depend on parameters that are themselves functions of the program's variables; this is what expresses layer normalization and attention (Definition 4.2, Appendix A).
- [[yang2020tensor]] adds the multiplication of a vector by a transposed matrix, which is what lets a program express backpropagation (Definition 7.1 of that paper).
- The dimensions of a program are the widths of the network it expresses. The main theorem of the source assumes they are equal; Appendix F allows them to differ between classes of vectors.
- The source writes the three rules in the notation of its own type system; this note writes them out in the wiki's symbols, with $m_1$ and $m_2$ for the dimensions.
