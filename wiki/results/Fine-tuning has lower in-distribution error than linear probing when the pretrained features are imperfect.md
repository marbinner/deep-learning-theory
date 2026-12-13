---
type: result
summary: When the true target is not in the span of the pretrained features, fine-tuning has a lower in-distribution risk than linear probing, with probability one.
rigor: proved
kind: proposition
provenance: published
source: "[[kumar2022fine]]"
locator: "Proposition 3.6"
assumes: ["[[Linear feature extractor with a linear head (definition)]]", "[[Fine-tuning (definition)]]", "[[Linear probing (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Noiseless linear target]]", "[[Training span narrower than the input dimension]]", "[[In-distribution data on a low-dimensional subspace]]", "[[Target direction outside the pretrained feature space]]", "[[Fine-tuning converges to a local minimum]]"]
quantity: ["[[In-distribution risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Fine-tuning theory]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Take the setting of [[Out-of-distribution error of fine-tuning is bounded below by feature distortion]] with [[Training span narrower than the input dimension]] and [[In-distribution data on a low-dimensional subspace]]: a [[Linear feature extractor with a linear head (definition)|linear feature extractor and head]], [[Fine-tuning (definition)|fine-tuning]] and [[Linear probing (definition)|linear probing]] under [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]], and a [[Noiseless linear target|noiseless linear target]]. Let $\mathcal{R}_0$ be the row space of $\Phi_0$, and $R_{\mathrm{aug}}$ the span of $w^\star$ together with $\mathcal{R}_0$, as [[Target direction outside the pretrained feature space]] names it. Suppose the target direction lies outside the pretrained feature space and the data subspace is not orthogonal to $R_{\mathrm{aug}}$, as that assumption says, and that fine-tuning converges to a local minimum ([[Fine-tuning converges to a local minimum]]).

Then, with probability one over the draw of the training examples, the fine-tuning limit has the smaller in-distribution risk:

$$R_{\mathrm{id}}\bigl(v_{\mathrm{ft}}^\infty,\Phi_{\mathrm{ft}}^\infty\bigr) < R_{\mathrm{id}}\bigl(v_{\mathrm{lp}}^\infty,\Phi_0\bigr).$$

```quote
In the linear overparameterized setting, under the ID subspace assumption (Assumption 3.4), let $R_{0}=\mbox{rowspace}(B_{0})$, and ${R_{\mathsf{aug}}}=\mbox{Span}(\{w_{\star}\}\cup R_{0})$. Suppose $w_{\star}\not\in R_{0}$, $\cos\theta_{\mathsf{max}}(S,{R_{\mathsf{aug}}})\neq 0$, and that fine-tuning converges to a local minimum of its loss, then fine-tuning does better ID almost surely: $L_{\mathsf{id}}({v_{\mathsf{ft}}^{\infty}},{B_{\mathsf{ft}}^{\infty}})<L_{\mathsf{id}}({v_{\mathsf{lp}}^{\infty}},B_{0})$ with probability 1 (over the randomness of the training examples).
```

> [!notation]
> - $v_{\mathrm{ft}}$, $\Phi_{\mathrm{ft}}$ — the head and the feature extractor of fine-tuning.
> - $v_{\mathrm{lp}}^\infty$ — the head that linear probing converges to.

## Proof

In the source, Appendix A. Fine-tuning can move the extractor until a head fits the training data, whereas the frozen extractor of linear probing leaves a nonzero training error when the target direction is outside its row space.

## Remarks

- The source states the conclusion as "fine-tuning does better ID almost surely". This note writes it with the in-distribution risk, which is the quantity the source denotes by `L_id`.
- The statement compares predictions at convergence, not at a finite time; the source's conclusion is about the limit $(v_{\mathrm{ft}}^\infty,\Phi_{\mathrm{ft}}^\infty)$.