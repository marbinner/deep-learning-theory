---
type: result
summary: At fixed total weight-storage budget and fixed precision, deeper quantized ReLU networks have a larger proper-quantization regime than wider ones.
rigor: proved
kind: proposition
provenance: published
source: "[[ou2024three]]"
locator: "Section 5, after Theorem 5.1"
assumes: ["[[Fixed memory budget for fixed-point weights]]", "[[Quantized ReLU network class]]", "[[Target in a Hölder ball on the unit cube]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let the total weight-storage budget $N_{\mathrm{mem}}=m^{2}L(\kappa+3)$ and the precision $\kappa$ be fixed, so that the width $m$ and depth $L$ vary together subject to $m^{2}L$ fixed. Then for the [[Target in a Hölder ball on the unit cube|1-Lipschitz functions on $[0,1]$ bounded by one]], a deeper choice of architecture (smaller $m$ and larger $L$) yields a larger interval of precisions belonging to the proper-quantization regime than a wider choice with larger $m$ and smaller $L$.

```quote
Specifically, assume that one operates under a total memory budget for the storage of approximating neural networks in $\mathcal{R}_{b}^{1}(W,L)$. Recalling that $b+3$ bits are required to store an individual network weight, the overall fixed bit budget is given by $n:=W^{2}L(b+3)$. Seeking memory optimality, we now ask which choices of $W$ and $L$ maximize the size of the proper-quantization regime. With $L=\frac{n}{W^{2}(b+3)}$, it follows that $\bigl[E_{2,2}\frac{\log(W)}{L},E_{2,1}L\log(W)\bigr)=\bigl[\frac{E_{2,2}\log(W)W^{2}(b+3)}{n},\frac{E_{2,1}\log(W)n}{W^{2}(b+3)}\bigr)$, which shows that for $n$ and $b$, and hence $W^{2}L$, fixed, deep networks will result in larger proper-quantization regimes than wide networks.
```

## Proof

Section 5 of [[ou2024three]], after Theorem 5.1: substituting $L=N_{\mathrm{mem}}/(m^{2}(\kappa+3))$ into the boundaries of the proper-quantization regime gives a lower boundary proportional to $m^{2}$ and an upper boundary proportional to $m^{-2}$, so decreasing $m$ and increasing $L$ at fixed $m^{2}L$ widens the interval.

## Remarks

- The source presents this as a depth-width tradeoff in neural network approximation and notes that it adds to the existing literature on such tradeoffs.
- The condition concerns the size of the regime in which memory optimality holds; it does not add a new approximation rate.
