---
type: assumption
summary: The total number of bits N_mem = m^2 L(κ+3) used to store all weights is fixed, as is the precision κ, while width m and depth L vary together.
axis: regime
source: "[[ou2024three]]"
locator: "Section 5, after Theorem 5.1"
review: draft
---

For a fixed-point network in the [[Quantized ReLU network class|quantized ReLU network class]] $\mathcal{R}_{\kappa}^{1}(m,L)$, each weight takes $\kappa+3$ bits, so the total storage is

$$N_{\mathrm{mem}}:=m^{2}L(\kappa+3).$$

The condition fixes $N_{\mathrm{mem}}$ and $\kappa$ and lets the width $m$ and depth $L$ vary subject to that product, as when comparing deeper and wider networks at equal memory and precision. The source writes the budget as `n` and the width and depth as `W` and `L`.

```quote
Specifically, assume that one operates under a total memory budget for the storage of approximating neural networks in $\mathcal{R}_{b}^{1}(W,L)$. Recalling that $b+3$ bits are required to store an individual network weight, the overall fixed bit budget is given by $n:=W^{2}L(b+3)$. Seeking memory optimality, we now ask which choices of $W$ and $L$ maximize the size of the proper-quantization regime.
```

> [!notation]
> - $N_{\mathrm{mem}}$ — the total number of bits used to store the weights of the network; the source writes it `n`.

## Remarks

- The condition is on the regime of sizes, not on the target or the activation: it compares architectures at equal storage cost.
- The source's bit budget counts $\kappa+3$ bits per weight because the fixed-point grid of the [[Quantized ReLU network class|quantized ReLU network class]] with $a=1$ has $a+1=2$ binary digits before the binary point and a sign bit besides the $\kappa$ fractional bits.
