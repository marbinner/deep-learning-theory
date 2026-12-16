---
type: definition
kind: quantity
summary: The length in bits of the shortest self-delimiting program that prints a finite binary string on a fixed universal prefix machine and halts.
source: "[[grunwald2004shannon]]"
locator: "Definition 2.6"
review: draft
---

Let $s$ be a finite binary string and let $U$ be a fixed reference universal prefix machine. The **Kolmogorov complexity** of $s$, written $C(s)$, is the length $\lvert z \rvert$ in bits of the shortest binary program $z$ that $U$ prints $s$ from and halts:

$$C(s) = \min\bigl\{\lvert z \rvert : U(z) = s,\ z \in \{0,1\}^{\star}\bigr\} .$$

It is the prefix variant of Kolmogorov complexity: the programs on which $U$ halts form a prefix-free set, so a program is self-delimiting.

```quote
#### Definition 2.6

Let $U$ be our reference prefix machine satisfying for all $i\in{\cal N},y\in\{0,1\}^{*}$,
$U(\langle i,y\rangle)=\phi_{i}(y)$. The prefix Kolmogorov complexity of $x$ is

$\displaystyle K(x)$
$\displaystyle=$
$\displaystyle\min_{z}\{l(z):U(z)=x,z\in\{0,1\}^{*}\}=$

(2.3)

$\displaystyle=$
$\displaystyle\min_{i,y}\{l(\langle i,y\rangle):\phi_{i}(y)=x,y\in\{0,1\}^{*},i\in{\cal N}\}.$
```

> [!notation]
> - $s$ — a finite binary string: the object whose complexity is measured.
> - $z$ — a finite binary string read as a program for the universal prefix machine.
> - $U$ — the fixed reference universal prefix machine: a prefix machine that can simulate every prefix machine.
> - $C$ — the Kolmogorov complexity of a finite binary string, in bits.

## Remarks

- The source writes the string `x`, the complexity `K(x)` and the length `l(z)`. Here the string is $s$, the complexity is $C(s)$ because $K$ is a kernel and $x$ an input throughout the wiki, and the length is $\lvert z \rvert$ because $l$ is a layer index.
- The source extends the same definition to partial recursive functions and probability mass functions: the complexity of a function is the length in bits of the shortest program for a Turing machine that computes it (Section 2.2.3). The universal prior below uses the definition for a sub-probability mass function.
- The complexity depends on the choice of universal machine only up to an additive constant independent of the string ([[Kolmogorov complexity is machine-independent up to an additive constant]]). It is not computable ([[Kolmogorov complexity is not computable]]).
- A finite binary string can always be printed by a program that contains it, so its complexity is at most its length plus a constant; strings with much smaller complexity are the compressible ones.
