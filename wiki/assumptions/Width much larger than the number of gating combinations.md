---
type: assumption
summary: The hidden width is much larger than the number of ordered gate combinations of the network, so the effective weights can take any value in their full dimension.
axis: regime
source: "[[li2022globally]]"
locator: "Section 2, Memory Capacity"
review: draft
---

In a [[Gated deep linear network (definition)|gated deep linear network]] of depth $L$ (with $L-1$ hidden layers), hidden width $m$ and $M$ gating units, the hidden width is much larger than the number $M^{L-1}$ of ordered gating combinations that multiply an input coordinate, $m \gg M^{L-1}$. The source writes the condition as `N >> M^L` with its `L` counting hidden layers, which is the wiki's $L-1$.

```quote
To calculate the capacity of GGDLNs, note that the input-output relation
given by Eq.1 can be alternatively
expressed as $f({\bf x})=\sum_{m_{1},\cdots,m_{L},j}W_{m_{1},\cdots,m_{L},j}^{{\rm eff}}x_{m_{1},\cdots,m_{L},j}^{{\rm eff}}$,
which is a linear combination of the effective input $x_{m_{1},\cdots,m_{L},j}^{{\rm eff}}=g_{m_{1}}({\bf x})g_{m_{2}}({\bf x})\cdots g_{m_{L}}({\bf x})x_{j}$
($m_{l}=1,\cdots,M$;$j=1,\cdots,N_{0}$), with some effective weights
${\bf W}^{{\rm eff}}$ which is a complicated function of ${\bf a}$
and ${\bf W}$. Here $m_{l}$ is the index of the gatings in the $l$-th
layer. As the gating units are shared across layers, the effective
input ${\bf x}^{{\rm eff}}$ has $N_{0}\binom{M+L-1}{L}$ independent
dimensions. This combinatorial term represents the number of possible combinations of L gatings selected from M total number of gatings. Assuming $N\gg M^{L}$ such that the effective weight $W_{m_{1},\cdots,m_{L},j}^{{\rm eff}}$
can take any desired value in the $N_{0}M^{L}$ dimensional whole space,
```

> [!notation]
> - $M$ — the number of gating units of the network.

## Remarks

- The condition is on the width against the architecture alone: it ensures that the effective weights of all gate combinations can be varied independently.
- The source uses the condition to identify the memory capacity with the number of independent effective input dimensions.
