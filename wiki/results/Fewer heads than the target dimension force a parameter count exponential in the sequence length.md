---
type: result
summary: "For single-layer transformers approximating the generalized D-retrieval targets of [[yu2025effect]], with fewer than D heads the minimum parameter count that reaches a given tolerance grows at least exponentially in the sequence length T."
rigor: proved
kind: theorem
provenance: published
source: "[[yu2025effect]]"
locator: "Theorem 2 (2)"
assumes: ["[[Single-layer transformer without layer normalization]]"]
independent-of: [initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

In the model of [[Single-layer transformer without layer normalization]] — one layer with $h$ heads of per-head embedding dimension $E$, a feed-forward block, no layer normalization — reading a sequence of $T$ tokens to one output vector, let $D$ be the intrinsic dimension of the target and $s$ the number of heads, with $s<D$. For every target $H$ of the generalized $D$-retrieval class of [[yu2025effect]] — dense in the continuous sequence-to-vector functions, its retrieval minima with unique global minima — under the source's Assumptions 1 and 2 (its Remark after Theorem 2: part (2) relies on these two alone), the minimum parameter count $M$ that makes the hypothesis class $\varepsilon$-approximate $H$ is $\Omega(\varepsilon^{-k})$ with

$$k=\frac{(\frac{1}{4}T-s-D+1)}{(E+1)s+1}-1,$$

which grows linearly in $T$ for fixed $s$, $D$ and $E$: with fewer heads than the target's dimension, efficient approximation forces a parameter count exponential in the sequence length. The proof is a pigeonhole argument on subsequences that attention maps together but the target separates, so the feed-forward block must disentangle representations whose relevant elements grow with $T$.

```quote
Theorem 2 highlights how approximation efficiency depends on head count: [...] too few force inefficient compression, and a single large head can rely on memorization. [...] establishing the first rigorous lower bounds for transformers in nonlinear settings.
```

> [!notation]
> - $T$ — the length of the input sequence; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $D$ — the intrinsic dimension of the target, the number of retrieval minima it asks for; the source writes it `D`.
> - $s$ — the number of heads when it is smaller than $D$; the source writes it `s`.
> - $E$ — the embedding dimension per head; the source writes it `n`, which this wiki gives to the number of training examples; the source's total embedding dimension is $Eh$.
> - $M$ — the parameter count of the model; the source writes it `M`.
> - $\varepsilon$ — the approximation tolerance of the class, as the source's Definition 1 states it; the source writes it `\epsilon`.

## Remarks

- The bound holds for the dense retrieval class the authors construct, not for every continuous target, and its constant is explicit only in the regime where $d$ and $D$ are small against $T$, which is small against $1/\varepsilon$ (their Remark after Theorem 2).
- The source's Remark states Theorem 2 (2) relies only on their Assumptions 1 and 2; Assumption 3, needed by parts (1) and (3), is not used.
- The source's own Case (1) shows $D$ heads suffice with polynomial parameter count, so the transition at $h=D$ is the theorem's content.
- Nothing is said about training: the bound is on approximation by the hypothesis class.