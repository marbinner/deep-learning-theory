---
type: result
summary: "A statistical query algorithm that solves the sparse parity problem with a given tolerance needs a number of queries exponential in the parity degree."
rigor: proved
kind: theorem
provenance: published
source: "[[barak2022hidden]]"
locator: "Appendix A.1"
assumes: ["[[Sparse parity (definition)]]", "[[Statistical query algorithm (definition)]]"]
independent-of: [architecture, initialization, objective, regime]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the target be the $(d,k)$-sparse parity problem. Then every [[Statistical query algorithm (definition)|statistical query algorithm]] that solves it with tolerance $\tau$ and $Q$ queries satisfies

$$Q/\tau^{2} = \Omega\bigl(d^{k}\bigr).$$

The number of queries is therefore exponential in $k$, while $\Theta(k \log d)$ samples suffice to identify the relevant set statistically.

```quote
It can be shown that Equation 2 implies that each query will have a non-trivial correlation only with a small fraction (namely, $1/\tau^{2}$) of the possible parities, which then implies that an SQ algorithm which solves the $(n,k)$-parity problem using $T$ queries of tolerance $\tau$ must satisfy $T/\tau^{2}\geq\Omega(n^{k})$.
```

> [!notation]
> - $Q$ — the number of statistical queries that the algorithm asks.
> - $\tau$ — the tolerance of a statistical query: the largest error of an answer.

## Proof

The source derives the bound from the orthogonality of parities under the correlation inner product: a query correlates non-trivially with only a $1/\tau^2$ fraction of the possible parities, so that $Q/\tau^2 = \Omega(d^{k})$. It cites Kearns (1998) as the origin of the SQ model and says that the bound follows from the orthogonality of the parities; it does not reprove it.

## Remarks

- This is a lower bound for a restricted model of computation, not for every algorithm. The source notes that noiseless parities are learnable in polynomial time by Gaussian elimination, and it states separately, as a conjecture of Alekhnovich's, that learning sparse *noisy* parities is believed to be hard even at a very small noise level, which the source writes as `o(1)` or `n^{-δ}` with `δ` an exponent (Section 2 and Appendix A.1). Here `n` is the number of bits, as in the source; the wiki writes the number of bits $d$ ([[Sparse parity (definition)]]).
- The source states the bound for constant noise; the number of samples that suffices statistically grows as $k \log d$, which is far smaller.
- The wiki's [[Statistical query framework]] is the planned article on the model; this note defines only the algorithm and states one lower bound in it.