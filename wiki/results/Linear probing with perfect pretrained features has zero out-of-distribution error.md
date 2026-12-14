---
type: result
summary: With perfect pretrained features and a non-degenerate data subspace, linear probing attains zero out-of-distribution error.
rigor: proved
kind: proposition
provenance: published
source: "[[kumar2022fine]]"
locator: "Proposition A.20"
assumes: ["[[Linear feature extractor with a linear head (definition)]]", "[[Linear probing (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Noiseless linear target]]", "[[Training span narrower than the input dimension]]", "[[Out-of-distribution data outside the training span]]", "[[Perfect pretrained features]]"]
quantity: ["[[Out-of-distribution risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Fine-tuning theory]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Take the [[Linear feature extractor with a linear head (definition)|linear feature extractor and head]] with [[Perfect pretrained features|perfect pretrained features]], $\Phi_0 = U \Phi^\star$, trained by [[Linear probing (definition)|linear probing]] under [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]], with a [[Noiseless linear target|noiseless linear target]]. Let the out-of-distribution inputs satisfy [[Out-of-distribution data outside the training span]], and suppose the cosine of the largest principal angle between the row space of the pretrained extractor and the in-distribution subspace is positive, so the true features are not orthogonal to the subspace.

Then the head $v_{\mathrm{lp}}^\infty$ that linear probing converges to gives zero out-of-distribution risk:

$$R_{\mathrm{ood}}\bigl(v_{\mathrm{lp}}^\infty,\Phi_0\bigr)=0 .$$

```quote
In the overparameterized linear setting, let $R=\mbox{rowspace}(B_{0})$. If $B_{0}=B_{\star}$, and $\cos\theta_{\mathsf{max}}(S,R)>0$, then $L_{\mathsf{ood}}({v_{\mathsf{lp}}^{\infty}},B_{0})=0$ for all $t$.
```

> [!notation]
> - $v_{\mathrm{lp}}^\infty$ — the head that linear probing converges to.

## Proof

In the source, Appendix A.7. The nonzero principal angle makes the linear-probing loss strongly convex in the head, the well-specified target gives a zero-loss head, and gradient flow converges to it.

## Remarks

- The statement is the source's Proposition A.20. Its non-degeneracy assumption is the first half of [[Non-degenerate overlap of the true feature space with the data]]: the cosine of the largest principal angle between the row space of the pretrained extractor and the in-distribution subspace is positive, so the true features are not orthogonal to the subspace. The other half, about the orthogonal complement of the subspace, is not needed here.
- With perfect features, linear probing already attains the zero error that [[A linear-probed head keeps fine-tuning at zero out-of-distribution error with perfect features|starting fine-tuning from its head]] preserves.