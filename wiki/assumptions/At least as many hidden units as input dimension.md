---
type: assumption
summary: The trained network has at least as many hidden units as the input dimension, the over-parameterized case, including the case of equal widths.
axis: regime
source: "[[arjevani2022annihilation]]"
locator: "Section 4"
review: draft
---

The trained two-layer network has at least as many hidden units as the input dimension $d$, the over-parameterized case, including the case in which the two are equal. The condition includes the case in which the width equals $d$, in which the spurious minima of the families of interest are present, and the case in which the width is larger than $d$, in which adding neurons annihilates them; it is the regime in which the symmetry structure that the analysis of [[arjevani2022annihilation]] exploits is defined. The source writes the width as `k`, which the wiki's registry reserves for an index or a count, so this note reads that `k` as the width of the trained network and writes the width in words.

```quote
Let $k\geq d$. Regard $M(k,d)$ as an $S_{d}$-representation (diagonal action on $M(d,d)\subset M(k,d)$). By restriction, $M(k,d)$ is a $S_{q}\times S_{p}$-representation, where $q=d-p$, $p<q$, and $S_{q}\times S_{p}\subset S_{d}$.
```

## Remarks

- The source states the condition once, in Section 4, and every theorem behind it — Theorems 2, 3 and 4 — is stated under it; the case of equal widths is covered, and the source's Theorem 4 says that the symmetric minima are present when the width equals $d$ and are annihilated at $d+1$ or $d+2$ neurons.
- This is weaker than [[More hidden units than target units]], which requires the trained network to be wider than the target that generated the labels, and it is a condition of a different kind: it compares the width to the input dimension, not the two widths of a trained and a target network.
- The condition is on the regime and not on the architecture: the trained network is a two-layer ReLU network with a free readout, and the input is a standard Gaussian in $\mathbb{R}^d$.
