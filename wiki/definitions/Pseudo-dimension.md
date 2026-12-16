---
type: definition
kind: quantity
summary: The largest VC dimension over thresholds of the class of binary functions obtained by thresholding the real-valued functions of a class.
source: "[[edelman2022inductive]]"
locator: "Appendix A.3"
review: draft
---

For a class $\mathcal{F}$ of real-valued functions on an input space $\mathcal{X}$, the **pseudo-dimension** is

$$\mathrm{Pdim}(\mathcal{F}):=\max_{c\in\mathbb{R}}\operatorname{VCdim}\bigl(\{x\mapsto\operatorname{sign}(f(x)-c):f\in\mathcal{F}\}\bigr),$$

where $\operatorname{VCdim}$ is the [[VC dimension (definition)|VC dimension]] of the class of binary functions obtained by thresholding every $f\in\mathcal{F}$ at $c$.

```quote
The pseudo-dimension of a concept class $\mathcal{F}$ is defined as

$$\mathrm{Pdim}(\mathcal{F}):=\max_{c\in\mathbb{R}}\mathrm{VCdim}(\{h(x)=\sign(f(x)-c):f\in\mathcal{F}\})$$
```

> [!notation]
> - $\mathrm{Pdim}(\mathcal{F})$ — the pseudo-dimension of the class $\mathcal{F}$.
> - $c$ — the threshold at which the functions of the class are thresholded to binary functions.
> - $\operatorname{sign}$ — the sign function: it is $+1$ on positive arguments and $-1$ on negative ones.

## Remarks

- The definition is the one the source gives in Appendix A.3 for a concept class; it is the real-valued analogue of the VC dimension, with one threshold shared by the class. The source writes `\mathrm{sign}` for the sign function, while this note writes `\operatorname{sign}`; the notation is otherwise the same.
- The source motivates the quantity when it asks whether a transformer self-attention head has a capacity bound of VC type independent of the context length (Section 4.2); [[Unbounded transformer heads have pseudo-dimension logarithmic in context length]] answers that question in the negative.
