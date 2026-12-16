---
type: result
summary: "On a pairwise retrieval target with intrinsic dimension D from 2 to 6, two-layer transformers with D heads in each layer reach much lower validation error than configurations with D minus 1 heads in either layer."
rigor: empirical
provenance: published
source: "[[yu2026infoflow]]"
locator: "Section 6.1, Proposition 1 and Figure 1(a); Appendix C.4, Table 11"
assumes: ["[[Pairwise retrieval target]]", "[[Isotropic Gaussian covariates]]", "[[Two-layer transformer without positional encoding]]", "[[Trained with AdamW and cosine annealing]]", "[[Sequence length 64 and intrinsic dimension from 2 to 6]]"]
unreported: [objective, initialization]
about: ["[[Expressivity of transformers]]"]
architectures: ["[[Transformers]]"]
supports: ["[[Efficient approximation of D-retrieval targets needs L times h at least D]]"]
review: draft
---

On the [[Pairwise retrieval target]] of [[yu2026infoflow]] with intrinsic dimension $D\in\{2,3,4,5,6\}$, sequence length $T=64$ and token dimension $d=4$, two-layer [[Transformers]] trained with AdamW and 16 random seeds reach a much lower mean best validation normalized mean squared error with $(h_1,h_2)=(D,D)$ heads than with $(D-1,D)$ or $(D,D-1)$ heads. Across the five values of $D$, the mean best validation error for $(D,D)$ lies between $5.89\times 10^{-5}$ and $1.99\times 10^{-3}$, against $4.46\times 10^{-3}$ to $5.89\times 10^{-2}$ for the two reduced configurations; the gap is two to three orders of magnitude for $D\le 4$, about one order of magnitude at $D=5$, and narrower still at $D=6$.

```quote
We train two-layer Transformers with sequence length $T=64$ on the target (6) for $D=2,3,4,5,6$, comparing three head configurations for each $D$: $(D,D)$, $(D-1,D)$, and $(D,D-1)$. As shown in Figure 1(a), the results exhibit a sharp phase transition at $h_{1}=h_{2}=D$. The $(D,D)$ configuration achieves best validation NMSE on the order of $10^{-5}$ across all values of $D$, while the $(D-1,D)$ and $(D,D-1)$ configurations achieve NMSE on the order of $10^{-3}$ to $10^{-2}$, a gap of two to three orders of magnitude.
```

> [!notation]
> - $h$ — the number of heads of a multi-head attention layer.

## Method

In the source, Section 6.1 and Appendix C.4. The target is the [[Pairwise retrieval target]] with $D\in\{2,3,4,5,6\}$ distinct randomly generated matrices $A_i\in\mathbb{R}^{d\times d}$ fixed throughout training, sequence length $T=64$ and token dimension $d=4$. The $n=36{,}000$ training examples are independent token sequences whose tokens are independent draws $x\sim\mathcal{N}(0,I_d)$ under [[Isotropic Gaussian covariates]], with $4{,}000$ held-out validation examples.

Each $D$ is trained in three head configurations: $(h_1,h_2)=(D,D)$, $(D-1,D)$ and $(D,D-1)$, with no positional encoding under [[Two-layer transformer without positional encoding]]. Each configuration is trained for 16 independent runs with different seeds by [[Trained with AdamW and cosine annealing]] with learning rate $10^{-3}$, weight decay $10^{-2}$ and a cosine annealing schedule. The reported quantity is the mean over the 16 seeds of the best validation normalized mean squared error during training.

The source's Table 11 gives the following mean best validation errors for $D=2,3,4,5,6$:

| $D$ | $(D,D)$ | $(D-1,D)$ | $(D,D-1)$ |
|---|---|---|---|
| $2$ | $5.89\times 10^{-5}$ | $5.89\times 10^{-2}$ | $3.67\times 10^{-2}$ |
| $3$ | $6.37\times 10^{-5}$ | $2.64\times 10^{-2}$ | $2.07\times 10^{-2}$ |
| $4$ | $6.92\times 10^{-5}$ | $1.39\times 10^{-2}$ | $1.30\times 10^{-2}$ |
| $5$ | $4.69\times 10^{-4}$ | $4.46\times 10^{-3}$ | $7.19\times 10^{-3}$ |
| $6$ | $1.99\times 10^{-3}$ | $6.26\times 10^{-3}$ | $7.67\times 10^{-3}$ |

## Remarks

- The quoted summary says the $(D,D)$ error is on the order of $10^{-5}$ across all $D$, while Table 11 gives $4.69\times 10^{-4}$ at $D=5$ and $1.99\times 10^{-3}$ at $D=6$; the statement above uses the table's values. The source's prose in Section 6.1 and Appendix C.4 also reports a gap of two to three orders of magnitude for $D\le 5$, while Table 11 gives ratios of about $9.5$ and $15.3$ at $D=5$. The source attributes the narrower gap at $D=6$ to the increased difficulty of training larger head counts at fixed sequence length $T=64$.
- The source's informal Proposition 1 predicts, from its InfoFlow counting argument for max-position aggregation, that $h_1\ge D$ is needed and $(D,D)$ suffices; the proposition is not a proof, and the experiment tests only the three configurations $(D,D)$, $(D-1,D)$ and $(D,D-1)$ at $D\le 6$, $T=64$ and $d=4$.
- The source says the experiment extends the single-layer finding of [[yu2025effect]] to the multi-layer setting: a two-layer transformer with fewer than $D$ heads in the first layer cannot approximate a target of intrinsic dimension $D$ efficiently, regardless of the second layer's configuration (Section 6.1). The source's target here is the [[Pairwise retrieval target]], whose Dimension and Order of Comparison are both $2$ (Proposition 1 and Appendix B.1).
- The source does not report the training objective or the parameter initialization, which are listed as unreported; it also does not report a batch size, number of training steps or stopping rule.
- In its Appendix C.1 experiment on the generalized $D$-retrieval target with $D=6$, the source trains two-layer transformers with $(6,6)$, $(5,5)$ and $(5,6)$ heads and measures argmax-token recovery from each head's post-attention state; recovery improves most when $h_1\ge D$, but that experiment does not test head counts near the threshold where depth times heads per layer equals $D$.
