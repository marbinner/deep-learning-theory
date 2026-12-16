---
type: conjecture
summary: "If the low-degree likelihood ratio has bounded norm at a degree slightly larger than the logarithm of the problem size, no polynomial-time algorithm strongly distinguishes the distributions."
status: open
provenance: published
source: "[[kunisky2020notes]]"
locator: "Conjecture 1.16"
assumes: []
uses: ["[[Low-degree likelihood ratio]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
models: []
architectures: []
about: ["[[Low-degree polynomial method]]"]
review: draft
---

Let $\mu$ and $\nu$ be sequences of probability distributions on a common sequence of measurable spaces that are sufficiently nice in the sense of the source. If there exist $\varepsilon>0$ and a degree $D=D(M)\ge(\log M)^{1+\varepsilon}$ for which the degree-$D$ [[Low-degree likelihood ratio|low-degree likelihood ratio]] $\Lambda^{\le D}$ has bounded $L^2(\nu)$ norm as the problem size $M\to\infty$, then there is no polynomial-time algorithm that strongly distinguishes $\mu$ and $\nu$, that is, decides between them with both error probabilities tending to zero.

```quote
#### Conjecture 1.16 (Informal) .

For “sufficiently nice” sequences of probability measures $\underline{\smash{\mathbb{P}}}$ and $\underline{\smash{\mathbb{Q}}}$, if there exists $\varepsilon>0$ and $D=D(n)\geq(\log n)^{1+\varepsilon}$ for which $\|L_{n}^{\leq D}\|$ remains bounded as $n\to\infty$, then there is no polynomial-time algorithm that strongly distinguishes (see Definition 1.2) $\underline{\smash{\mathbb{P}}}$ and $\underline{\smash{\mathbb{Q}}}$.
```

> [!notation]
> - $M$ — the problem size, which grows to infinity.
> - $\varepsilon$ — a positive exponent by which the degree exceeds $\log M$.

## Remarks

- The source states this as an informal conjecture and leaves the meaning of "sufficiently nice" informal, discussing it in Section 4.2.4 of [[kunisky2020notes]]. The source writes the problem size as `n`; this note writes $M$, because $n$ is the number of training examples in this wiki.
- The source also states a refined informal version: if a polynomial-time algorithm strongly distinguishes the two distributions, then the low-degree likelihood ratio norm diverges at every degree $D$ that grows without bound (Conjecture 4.6 of [[kunisky2020notes]]).
- A formal variant of the low-degree conjecture, stated in [[holmgren2020counterexamples]] as Conjecture 2.1, is refuted there in the real-valued case under the resampling noise operator; see [[Real-valued counterexample to the formal low-degree conjecture]].
