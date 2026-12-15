---
type: result
summary: In a linearized causal-attention model at random initialization, causal masking gives a logarithmic primacy tail and residual connections an isolated recency spike, with a suppressed middle of order 1/(D-1)! for depth D.
rigor: proved
kind: theorem
provenance: published
source: "[[chowdhury2026lost]]"
locator: "Sections 3 and 4, Eqs. (5)–(6)"
assumes: ["[[Causal attention mask]]", "[[Residual connection]]", "[[Random Gaussian initialization of a decoder transformer]]", "[[Number of tokens tending to infinity]]"]
independent-of: [data, target, objective, algorithm]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Consider a decoder transformer at [[Random Gaussian initialization of a decoder transformer|random Gaussian initialization]], reduced to its routing components: [[Causal attention mask|causal attention]] at initialization, where the expected query-key dot product is zero and the causal softmax averages uniformly over the past tokens, and [[Residual connection|residual connections]] with mixing weight $\alpha\in[0,1]$. In the continuous large-length limit of [[Number of tokens tending to infinity|number of tokens tending to infinity]], for depth $D$, the influence of an input token at normalized position $z\in(0,1]$ on the final token is derived from powers of the Cesàro matrix. With causal masking alone it is $G_D(z)=(\log(1/z))^{D-1}/(D-1)!$, which diverges as $z\to 0$ and gives the primacy tail. With residual connections it is

$$Q_D(z)=(1-\alpha)^D\delta(1-z)+\sum_{r=1}^{D}\binom{D}{r}(1-\alpha)^{D-r}\alpha^r \frac{1}{(r-1)!}\left(\log\frac{1}{z}\right)^{r-1},$$

which adds an isolated recency spike at $z=1$ and a middle suppressed by the factorial denominator, of order $1/(D-1)!$ relative to the extremes. Because an isotropic Gaussian query-key distribution is invariant under the rotations of rotary positional embeddings, the expected causal attention at initialization remains uniform with or without RoPE, so the U-shape is a property of causal masking and residual connections and is independent of rotary position embeddings.

```quote
We have presented an exact analytical model proving that the “Lost in the Middle” phenomenon is a structural inevitability of deep autoregressive transformers. Causal masking guarantees primacy; residuals guarantee a recency anchor.
```

> [!notation]
> - $D$ — the number of layers of the transformer, the source's `H`.
> - $z$ — the normalized input position in $(0,1]$, with the final token at $z=1$.
> - $\alpha$ — the mixing weight of the residual connection, in $[0,1]$; $\alpha=1$ is pure causal averaging.
> - $G_D(z)$ — the influence density of input position $z$ on the final token with causal masking only at depth $D$.
> - $Q_D(z)$ — the influence density with residual connections as well, including the delta at $z=1$.
> - $\delta$ — the Dirac delta distribution at the final token.

## Proof

The source computes the exact discrete powers of the Cesàro matrix and its residual perturbation in Section 3 and Eqs. (1)–(2), takes the continuous large-length limit in Section 3.2, and evaluates the resulting integral recursion in Section 4 and Appendix C to obtain Eqs. (5)–(6). The rotational-symmetry argument for rotary position embeddings is Section 4.3.

## Remarks

The derivation is for a linearized value pathway at initialization and omits the position-wise MLP and the nonlinear score pathway, which the source argues vanishes at initialization and would be learned during training. It is a statement about the input-output Jacobian of the model, not about retrieval accuracy; the paper states explicitly that the Jacobian norm is not claimed to measure retrieval accuracy. The empirical companion is [[Untrained decoder transformers have a U-shaped input-output Jacobian at initialization]]. This result gives an architectural origin for a U-shaped position bias rather than evidence for the conjecture's relevance-competition mechanism, so it has no support or contradiction relation to the conjecture.
