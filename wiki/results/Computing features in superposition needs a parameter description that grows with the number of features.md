---
type: result
summary: Computing many features in superposition needs a parameter description that grows with their number, so a network of m neurons with square weight matrices computes at most of order m squared over log m features.
rigor: proved
kind: corollary
provenance: published
source: "[[adler2024complexity]]"
locator: "Corollary 4.2.2 and Section 4"
assumes: ["[[Feature sparsity]]", "[[Universal AND circuit]]", "[[Parameter-driven algorithm]]", "[[Square weight matrices]]"]
independent-of: ["initialization", "objective", "regime"]
about: ["[[Computation in superposition]]"]
review: draft
---

Let the target be an ordered $Q$-tuple of distinct pairwise conjunctions of $N$ Boolean features, with $Q \le \binom{N}{2}$, and let the input satisfy [[feature sparsity]] with limit $s = 2$. Let the algorithm be [[parameter-driven algorithm|parameter-driven]] for this task, and suppose that for some $\delta < 1/2$ it returns the right value on at least a fraction $1 - \delta$ of the $2$-sparse inputs. Then, for almost every such tuple, its parameter description has at least $\Omega(Q \log Q)$ bits; for an unordered set of $Q \le \binom{N}{2}/2$ conjunctions the paper proves only $\Omega(Q)$ bits when errors are allowed and $\delta < 1/8$, in its Corollary A.2.4. In a network with [[square weight matrices]] and a constant number of bits per parameter, this requires $\Omega(\sqrt{Q \log Q})$ neurons. A network with $m$ neurons therefore computes at most $O(m^2/\log m)$ features of this kind.

> [!notation]
> - $Q$ — the number of features that a layer computes.
> - $N$ — the number of features.
> - $\delta$ — the fraction of the inputs on which the algorithm may return the wrong value.

```quote
For any $m$, $m^{\prime}$ with $m^{\prime}\leq{m\choose 2}$, let $T$ be any parameter driven algorithm that computes $2$-AND${}_{m,m^{\prime}}$ $\epsilon$-correctly. $T$ requires a parameter description length of at least $\Omega(m^{\prime}\log m^{\prime})$.
```

## Proof

In the source, in Appendix A. When the algorithm is always right, the argument is a count: there are more ordered $Q$-tuples of conjunctions than there are parameter strings of the stated length, and two tasks that differ on some input need different strings. When it may be wrong on a fraction $\delta$ of the inputs, the paper chooses a subset of the tasks that differ on more than a fraction $2\delta$ of the inputs, and uses them as an error-correcting code, with the parameter string as the message. The step from the length of the description to the number of neurons uses that a network of depth $L$ with square $m \times m$ weight matrices has $O(L m^2)$ parameters, and the paper assumes a constant number of bits for each.

## Remarks

The paper writes `m'` for the number of conjunctions, `m` for the number of features and `ε` for the fraction of inputs on which the algorithm may be wrong; this page writes $Q$, $N$ and $\delta$, because $m$ is the width here and the paper's `ε` is not the interference of a read-off. The bound is for an ordered tuple of outputs, which the paper says is central to its lower-bound proofs; its unordered case with errors is the weaker $\Omega(Q)$.

The bound on the description is information-theoretic and holds for any architecture, activation and connectivity; only the step to neurons uses square matrices. The paper contrasts it with passive representation, where $n$ neurons can represent up to $2^{O(n)}$ features, and concludes that there is an exponential gap between representing features and computing with them. It gives a network with $O(\sqrt{Q}\log Q)$ neurons for the same task, so the bound is tight up to a factor $\sqrt{\log Q}$.
