---
type: definition
kind: quantity
summary: The length in bits of the shortest self-delimiting program that prints a finite binary string when another finite binary string is given to it as side information.
source: "[[grunwald2004shannon]]"
locator: "Definition 3.2"
review: draft
---

Let $s$ and $r$ be finite binary strings. The **conditional Kolmogorov complexity** of $s$ given $r$, written $C(s \mid r)$, is the length $\lvert z \rvert$ in bits of the shortest binary program $z$ such that the reference universal prefix machine $U$ of [[Kolmogorov complexity (definition)]] prints $s$ and halts when given the pair $\langle z, r \rangle$:

$$C(s \mid r) = \min\bigl\{\lvert z \rvert : U(\langle z, r \rangle) = s,\ z \in \{0,1\}^{\star}\bigr\} .$$

It agrees with the unconditional complexity when $r$ is the empty string, for a reference machine chosen so that pairing a program with the empty string leaves it unchanged.

```quote
#### Definition 3.2

The conditional prefix Kolmogorov complexity of $x$ given $y$ (for
free) is

$$K(x|y)=\min_{p}\{l(p):U(\langle p,y\rangle)=x,p\in\{0,1\}^{*}\}.$$

We define

$$K(x)=K(x|\epsilon).$$
```

> [!notation]
> - $r$ — a finite binary string given to the program as side information; $\langle z, r \rangle$ is a fixed prefix-free pairing of the program and the side information.

## Remarks

- The source writes the string `x`, the side information `y`, the program `p` and the pair `\langle p,y\rangle`; here they are $s$, $r$, $z$ and $\langle z, r \rangle$, and the complexity is $C(s \mid r)$ rather than `K(x|y)`.
- The source puts $\langle z, r \rangle$, rather than $z$ alone, on the input tape of the universal prefix machine. The pair is encoded in a fixed prefix-free way, so the program can tell where it ends and the side information begins.
- The existing result on language-model bounds uses this conditional variant with the architecture as side information ([[The test loss of a language model is bounded by its empirical loss and its compressed size]]).
