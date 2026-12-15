---
type: conjecture
summary: "A necessary condition for an L-layer transformer to approximate the generalized D-retrieval targets efficiently is L times h at least D; the parameter count is conjectured to grow exponentially in a power of the sequence length."
status: open
provenance: published
source: "[[yu2025effect]]"
locator: "Conjecture 1"
assumes: ["[[Single-layer transformer without layer normalization]]"]
independent-of: [initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

In the model of [[Single-layer transformer without layer normalization]] extended to $L$ layers — no layer normalization, reading a sequence of $T$ tokens to one output vector, $h$ heads per layer of per-head embedding dimension $E$ — a necessary condition for efficient approximation of the generalized $D$-retrieval targets of [[yu2025effect]] is

$$L\cdot h\;\geq\;D.$$

When the head number is insufficient across layers, the source conjectures the parameter count scales, for some constants $a_{L}>0$ and $c_{L}>0$ depending only on depth $L$ (the source writes the second `b_{L}`), as

$$\log(\mathrm{ParamCount})=\Omega\!\Bigl(|\log\varepsilon|\cdot\tfrac{a_{L}\,T^{\,c_{L}}}{Eh}\Bigr),$$

with $\varepsilon$ the approximation tolerance. The one-layer case $L=1$ is proved: it is [[Fewer heads than the target dimension force a parameter count exponential in the sequence length]] (Theorem 2 (2) of the source), and its positive half is Theorem 2 (1).

```quote
A necessary condition for efficient approximation is $L\cdot h\;\geq\;D$. When the head number is insufficient across layers, we conjecture the lower-bound scaling for some constants $a_{L},b_{L}>0$ depending only on depth $L$ to be [...]
```

> [!notation]
> - $T$ — the length of the input sequence; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $D$ — the intrinsic dimension of the target, the number of retrieval minima it asks for; the source writes it `D`.
> - $E$ — the embedding dimension per head; the source writes it `n`, which this wiki gives to the number of training examples; the source's total embedding dimension is $Eh$.
> - $a_{L}$, $c_{L}$ — positive constants depending only on the depth $L$; the source writes them `a_{L}`, `b_{L}`, which this wiki gives to the bias vector.
> - $\mathrm{ParamCount}$ — the number of parameters of the model; the source writes it `\mathrm{ParamCount}`.
> - $\varepsilon$ — the approximation tolerance of the class; the source writes it `\epsilon`.

## Remarks

- The evidence is the one-layer theorem and one two-layer synthetic experiment: a two-layer transformer with no positional encoding and no layer norm verifies the transition at $D=L\cdot h$ (their Section 6.1, Table 5 in the Appendix).
- The authors conjecture their key one-layer lower bound survives layer normalization but do not prove it, and the conjecture inherits that gap.
- The constants $a_{L}$, $c_{L}$ are not determined; the conjecture fixes no regime for $T$ against $Eh$.