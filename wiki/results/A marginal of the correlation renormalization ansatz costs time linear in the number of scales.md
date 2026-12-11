---
type: result
summary: In the correlation renormalization ansatz, a marginal over k sites is computed without sampling in time of order e^k log N, where N is the number of sites of the lattice.
rigor: proved
kind: proposition
provenance: published
source: "[[beny2013deep]]"
locator: "Section 3"
assumes: ["[[Correlation renormalization ansatz]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
frameworks: ["[[Renormalization group and deep learning]]"]
about: ["[[Renormalization group and deep learning]]"]
review: draft
---

For a [[Correlation renormalization ansatz]] on a lattice of $N$ sites with $j_{\max}$ scales, a marginal distribution over any $k$ sites of the finest lattice $\Gamma_0$ can be computed exactly, without sampling, in a time of order

$$O\bigl(\mathrm{e}^k \log N\bigr).$$

The exponential is in the number $k$ of sites of the marginal and not in the number $N$ of sites of the lattice, so a marginal over a fixed number of sites costs a time logarithmic in the size of the system.

```quote
The causal properties inherent in the definition of MERA/CORA imply that a marginal over any finite group of $L$ sites can be computed (explicitly, i.e., without sampling) in a time of order $e^{L}\log(N)$. Indeed, due to the particular causal structure of the maps $\pi_{j}$, the past of any set of sites of $\Gamma_{j}$, namely those sites of $\Gamma_{j+1}$ on which their values depend explicitly through $\pi_{j}$, always ends up involving a constant number of sites independent of $N$ (and generally manageably small). This is illustrated in Figure 3.
```

## Proof

The source's argument is that the past of any set of sites at scale $j$ — the sites of scale $j+1$ on which their values depend through $g_j$ — involves a number of sites that is bounded by a constant independent of $N$, because each local map touches only the block of $2^D$ sites that a coarse site represents and its neighbours (Section 3, Figure 3). Summing over the past of the $k$ sites therefore visits a constant number of sites per scale, and there are $j_{\max} = O(\log N)$ scales. The sum over the values of the $k$ sites contributes the factor $\mathrm{e}^k$, which is exponential in the number of sites of the marginal.

## Remarks

- The source states the result for both MERA and its classical analogue CORA, and the argument depends only on the causal structure of the maps, not on the quantum or classical nature of the states (Section 3).
- For a fixed number of sites the cost is logarithmic in $N$, but for a number of sites that grows with $N$ the factor $\mathrm{e}^k$ dominates; the ansatz is efficient for local marginals, which is what the proposed learning procedure uses (Section 3.1).
- The source proposes to learn the maps scale by scale by comparing the data with these marginals, which is a use of the result rather than a part of it.
