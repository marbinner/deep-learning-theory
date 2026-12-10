---
type: definition
kind: object
aliases: [TC0 class, TC^0]
summary: The languages decided by circuit families of constant depth and polynomial size with unbounded fan-in AND, OR and threshold gates.
source: "[[merrill2022saturated]]"
locator: "Definition 8"
review: draft
---

$\mathsf{TC}^{0}$ is the class of languages $A\subseteq\{0,1\}^{\star}$ for which there is a [[Circuit family|circuit family]] recognizing $A$ with unbounded fan-in AND, OR and threshold gates, size at most polynomial in the input length $N$, and depth $O(1)$, a constant independent of $N$. A **threshold gate** $\tau_{\ge k}$ outputs $1$ on a bitstring $z$ exactly when at least $k$ of its bits are $1$, and $\tau_{\le k}$ is defined in the same way with at most $k$ bits. The family is non-uniform.

```quote
For a bitstring $x\in\{0,1\}^{*}$, define the threshold gate $\theta_{\geq k}(x)$ to return $1$ iff $\geq k$ bits in $x$ are $1$, and equivalently for $\leq k$. [...] Definition 8 . $\mathsf{TC}^{0}$ is the set of languages $\mathcal{L}\subseteq\{0,1\}^{*}$ such that there exists a circuit family recognizing $\mathcal{L}$ with unbounded arity $\{\wedge,\vee,\theta\}$ gates, $\mathrm{poly}(n)$ size, and $\mathrm{O}(1)$ depth.
```

> [!notation]
> - $\mathsf{TC}^{0}$ — the class of languages decided by constant-depth, polynomial-size circuit families with unbounded fan-in AND, OR and threshold gates.
> - $\tau_{\ge k}$ — a threshold gate that outputs $1$ when at least $k$ of its inputs are $1$.
> - $z$ — a bitstring, an input to a circuit.

## Remarks

The source writes the input length as `n`, a language as `\mathcal{L}` and the threshold gate as `\theta_{\ge k}`; this note writes them as $N$, $A$ and $\tau_{\ge k}$, because $n$ is the wiki's number of training examples, $\mathcal{L}$ is its training objective and $\theta$ is its parameter vector. The source records that the class [[AC0]] is a strict subset of $\mathsf{TC}^{0}$, and that $\mathsf{TC}^{0}$ contains parity, which is not in [[AC0]] ([[merrill2022saturated]], Section 4).
