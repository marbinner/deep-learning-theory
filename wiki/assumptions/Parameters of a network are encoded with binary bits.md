---
type: assumption
summary: Each real parameter of the network is stored in a fixed number of binary bits by truncation, so a p-parameter network with τ bits per parameter uses N_bits = τp bits.
axis: architecture
source: "[[mao2026neural]]"
locator: "Section 2.1 and Section 3"
review: draft
---

Each real parameter of the network is replaced by its truncated binary expansion in a fixed number $\tau$ of bits, giving a quantized parameter whose error is at most $A_{\max}2^{-\tau+2}$ on $[-A_{\max},A_{\max}]$. A network with $p$ parameters stored this way uses $N_{\mathrm{bits}}=\tau p$ bits in total. The network's layers evaluate the quantized parameters in exact arithmetic; the intermediate activations are not rounded.

```quote
Encodability quantifies how efficiently elements of a set can be represented using a fixed number of bits. A real number $y\in[-A,A]$ can be encoded in binary as $$y=\mathrm{sgn}(y)\sum_{k=-\infty}^{\lfloor\log_{2}A\rfloor}y_{k}\,2^{k},\qquad y_{k}\in\{0,1\}.$$ Using $\tau$ bits, a real number is approximated as $$y^{[\tau]}=\mathrm{sgn}(y)\sum_{k=\lfloor\log_{2}A\rfloor-\tau+2}^{\lfloor\log_{2}A\rfloor}y_{k}\,2^{k},\qquad y\in[-A,A],$$ yielding $$|y-y^{[\tau]}|\leq A\,2^{-\tau+2}.$$ [...] so the image has cardinality $2^{\tau}$, determined by the bit budget $\tau$.
```

> [!notation]
> - $A_{\max}$ — the bound on the absolute value of a real parameter before encoding; the source writes it `A`.
> - $\tau$ — the number of binary bits used to store one parameter; the source writes it `\tau`.
> - $N_{\mathrm{bits}}$ — the total number of binary bits used to represent the parameters; the source writes it `N_{\bm{b}}`.

## Remarks

- The source also allows $\tau$ to grow with the size of the network, so the number of bits is a resource counted separately from the number of parameters.
- The quantizer acts on weights and biases only; the activations of the network are exact real computations in this model.
