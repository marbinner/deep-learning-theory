---
type: result
summary: In a replacement model, an earlier transcoder feature contributes to a later one its activation times the dot product of its decoder vector with the later encoder vector.
rigor: proved
kind: proposition
provenance: published
source: "[[dunefsky2024transcoders]]"
locator: "Section 3.2.1, Equation 7, derived in Appendix D.2"
assumes: ["[[Transcoder]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Transcoders and crosscoders]]"]
review: draft
---

Let the MLP sublayer at layer $l$ of a transformer be replaced by a [[Transcoder]], and let the transcoder at a later layer $l'$ be the one whose features the contribution is measured on. Write $z_i^{(l)}(x)$ for the activation of feature $i$ of the layer-$l$ transcoder on the input $x$ to that sublayer, and $u_i^{(l)}$ for its decoder vector, the $i$-th column of $U^{(l)}$; write $w_{i'}^{(l')}$ for the encoder vector of feature $i'$ of the layer-$l'$ transcoder, the $i'$-th row of its encoder matrix. Then the contribution of feature $i$ to the activation of feature $i'$ on a token is

$$z_i^{(l)}(x) \; \bigl( u_i^{(l)} \cdot w_{i'}^{(l')} \bigr) ,$$

the product of the earlier feature's activation, which depends on the input, and the inner product of its decoder vector with the later feature's encoder vector, which does not depend on the input once the two transcoders are trained.

```quote
We begin by showing how to compute attributions between pairs of transcoder features. This attribution is given by the product of two terms: the earlier feature’s activation (which depends on the input to the model), and the dot product of the earlier feature’s decoder vector with the later feature’s encoder vector (which is independent of the model input).
```


## Proof

In the source, Appendix D.2. The encoder of the later feature is linear in the residual stream, and the residual stream is the sum of the outputs of the earlier sublayers, so the later feature's pre-activation is the sum over those outputs of the encoder vector's inner product with each of them. The layer-$l$ transcoder's output is $\sum_j z_j^{(l)}(x) \, u_j^{(l)}$ by its definition, so the term of feature $i$ is $z_i^{(l)}(x)$ times the inner product of $u_i^{(l)}$ with the later encoder vector. The source ignores the encoder bias and assumes the later feature is active, so that the rectifier does not change the contribution.

## Remarks

- The result is exact in the replacement model, in which the transcoder stands in for the sublayer. In the original model it holds up to the approximation of the sublayer's output by the transcoder's, which is the quantity the transcoder is trained to minimize ([[Transcoder]]).
- The source calls the second factor input-invariant: it can be computed from the weights alone, and its size measures how strongly one feature feeds another across all inputs. The first factor is the only part that changes from one input to the next. The source extends the analysis to a path through the output-value circuit of an attention head, where the attention score is treated as fixed (Section 3.2.2).
- The result is about a pair of features at the same token position, with no attention head between them. The source says that the generalization to longer paths is what makes the attributions usable for circuit analysis (Section 3.2.3).
