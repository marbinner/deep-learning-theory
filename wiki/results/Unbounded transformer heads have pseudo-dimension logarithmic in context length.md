---
type: result
summary: With embedding dimension three and an activation that separates values around one half, the class of transformer self-attention heads with unbounded weight norms has pseudo-dimension at least floor log T.
rigor: proved
kind: proposition
provenance: published
source: "[[edelman2022inductive]]"
locator: "Proposition 4.4"
assumes: ["[[Activation separates values around one half]]", "[[Unbounded self-attention heads have embedding dimension three]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Generalization bounds for transformers]]"]
uses: ["[[Transformer self-attention head]]", "[[Pseudo-dimension]]"]
quantity: ["[[Pseudo-dimension]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Let the embedding dimension and the hidden dimension of a [[Transformer self-attention head|transformer self-attention head]] be $m=3$, and let the value matrix $P$ and combined query-key matrix $M$ range over all of $\mathbb{R}^{3\times 3}$ with no norm bound ([[Unbounded self-attention heads have embedding dimension three]]). Suppose also that the activation satisfies [[Activation separates values around one half]]. Then the class $\mathcal F_{\mathrm{unbounded}}$ of these heads on sequences of length $T$ has pseudo-dimension at least $\lfloor\log T\rfloor$:

$$\mathrm{Pdim}(\mathcal F_{\mathrm{unbounded}})\ge\lfloor\log T\rfloor.$$

```quote
#### Proposition 4.4 .

When the embedding dimension is $d=3$, the class

$$\mathcal{F}_{{\mathsf{tf}\text{-}\mathsf{head}\text{-}\mathsf{unbounded}}}:=\{X\mapsto f_{\mathsf{tf{\text{-}}head}}(X;W_{V},W_{QK}):W_{V},W_{QK}\in\mathbb{R}^{d\times d}\}$$

of Transformer self-attention heads with unbounded norm has pseudo-dimension $\geq\lfloor\log T\rfloor$.
```

> [!notation]
> - $T$ — the context length: the number of tokens in one input sequence.
> - $\mathcal F_{\mathrm{unbounded}}$ — the class of transformer self-attention heads with embedding dimension three and unbounded weight matrices.

## Proof

The source proves Proposition 4.4 in Appendix A.3. It fixes the query token and restricts the value matrix to a single column, then, for context length a power of two, constructs $\log T$ input sequences whose tokens carry a fixed circular positional encoding together with one bit of the binary expansion of the position. For each target position it chooses a query-key vector of size $T^2$ that makes the softmax concentrate on that position; as a result, on the $i$-th input the output lies above the threshold of the activation's separating condition exactly when the $i$-th bit of the target position is one. The activation condition then turns these outputs into all binary labelings of the $\log T$ inputs, so they are shattered by thresholding and the pseudo-dimension is at least $\log T$. The restricted class is a subclass of the unbounded self-attention heads.

## Remarks

- The statement of Proposition 4.4 does not print the condition on the activation, but the proof in Appendix A.3 starts by assuming there is a threshold separating the activation values on values above and below one half. This note states the result under that condition as [[Activation separates values around one half]].
- The source's proof works with $T$ a power of two after the proposition is stated and says this is for simplicity; it does not spell out the reduction to arbitrary $T$, so this note follows the source's statement while recording that the proof paragraph works in the power-of-two case.
- The result is a lower bound: unbounded-norm heads have pseudo-dimension growing with the logarithm of the context length, so parameter counting in the embedding dimension alone cannot give a context-length-independent capacity bound of VC type (Section 4.2). [[A bounded-norm self-attention head has a covering number logarithmic in context length]] shows the contrasting upper bound when the weights are norm-bounded.
