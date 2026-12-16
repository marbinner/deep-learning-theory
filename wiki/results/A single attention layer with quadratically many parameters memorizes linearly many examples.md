---
type: result
summary: With head dimension equal to the embedding dimension and scalar output, a single multi-head attention layer with 2 h d squared plus lower-order parameters memorizes linearly many examples in the number of heads and the context length.
rigor: proved
kind: corollary
provenance: published
source: "[[mahdavi2024memorization]]"
locator: "Section 4, item (1) after Theorem 1"
about: ["[[Memorization capacity of transformers]]"]
assumes: ["[[Single-layer multi-head attention model (definition)]]", "[[Query vectors have Kruskal rank at least the context length]]", "[[Each context matrix has full row rank]]", "[[Context length is smaller than the embedding dimension]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

In the setting of [[A single multi-head attention layer memorizes linearly many examples per head]], let the head dimension equal the embedding dimension $d$, let the value and output dimensions be one, and let the context length satisfy $T<d$. Then a single multi-head attention layer with $2hd^2+hd+d$ parameters memorizes $\Omega(hT)$ examples, with $h$ heads.

```quote
Theorem 1 shows that an MHA with $2Hdd_{h}+Hdd_{v}+d{d_{\text{out}}}$ parameters can memorize at least $H\left(\min(n,d_{h})-1\right)+1$ examples under Assumptions 2 and 1. [...] (1) Suppose $d_{h}=d$ and scalar model output $d_{v}={d_{\text{out}}}=1$, then a MHA with $\Theta(Hd^{2})$ can memorize $\Omega(Hn)$ examples.
```

## Proof

This is the first of the three concrete settings that the source derives from [[A single multi-head attention layer memorizes linearly many examples per head]] (Section 4, after Theorem 1). Taking the head dimension equal to the embedding dimension and the value and output dimensions one in the parameter count of that theorem gives $2hd^2+hd+d$ parameters, and taking $E=d$ and $T<d$ in the capacity $h(\min(T,E)-1)+1$ gives $h(T-1)+1=\Omega(hT)$ examples.

## Remarks

- The source writes `H` for the number of heads, whose symbol in this wiki is $h$ because $H$ is the Hessian; the source also uses $n$ for the context length, which this wiki writes $T$.
- When the context length and embedding dimension are of the same order, the source notes that the bound matches the trivial upper bound that the number of real-valued labels memorized is at most the number of parameters up to a constant factor, for a vector output of dimension $d$.
