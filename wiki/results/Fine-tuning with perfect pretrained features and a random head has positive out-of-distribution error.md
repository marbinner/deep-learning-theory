---
type: result
summary: With perfect pretrained features, a randomly initialized head makes the out-of-distribution error of fine-tuning positive at every time.
rigor: proved
kind: proposition
provenance: published
source: "[[kumar2022fine]]"
locator: "Proposition 3.7"
assumes: ["[[Linear feature extractor with a linear head (definition)]]", "[[Fine-tuning (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Noiseless linear target]]", "[[Training span narrower than the input dimension]]", "[[Out-of-distribution data outside the training span]]", "[[Perfect pretrained features]]", "[[Random or zero initialization of the head]]", "[[Non-degenerate overlap of the true feature space with the data]]"]
quantity: ["[[Out-of-distribution risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Fine-tuning theory]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Take the setting of [[Out-of-distribution error of fine-tuning is bounded below by feature distortion]] with [[Perfect pretrained features]]: $\Phi_0 = U \Phi^\star$ for a rotation $U$. Let the out-of-distribution data satisfy [[Out-of-distribution data outside the training span]], and the true features satisfy [[Non-degenerate overlap of the true feature space with the data]]. Start fine-tuning from a [[Random or zero initialization of the head|randomly initialized head]].

Then the out-of-distribution risk of the fine-tuning iterates is positive at every time:

$$R_{\mathrm{ood}}\bigl(v_{\mathrm{ft}}(t),\Phi_{\mathrm{ft}}(t)\bigr) > 0 \qquad \text{for every } t \ge 0 .$$

```quote
Suppose we have perfect pretrained features $B_{0}=UB_{\star}$ for some rotation $U$. Let $R_{0}=\mbox{rowspace}(B_{0})$. Under the non-degeneracy conditions $\cos\theta_{\mathsf{max}}(R_{0},S)\neq 0,\cos\theta_{\mathsf{max}}(R_{0},S^{\perp})\neq 0$:

$$\forall t,L_{\mathsf{ood}}({B_{\mathsf{ft}}}(t)^{\top}{v_{\mathsf{ft}}}(t)) >0,\quad \text{if } v_{0}\sim\mathcal{N}(0,\sigma^{2}I) \text{ is randomly initialized (FT)},$$

$$\forall t,L_{\mathsf{ood}}({B_{\mathsf{ft}}}(t)^{\top}{v_{\mathsf{ft}}}(t)) =0,\quad \text{if } v_{0} \text{ is initialized to } {v_{\mathsf{lp}}^{\infty}} \text{ (LP-FT)}.$$
```

## Proof

In the source, Appendix A.2: Theorem 3.3 with perfect features, so that the distance from $\Phi_0$ to $\Phi^\star$ is zero, gives the positive lower bound at every $t$, because a random head makes the alignment error positive with probability one. Appendix A.7 restates the proposition and proves its LP-FT half.

## Remarks

- The source states this as one proposition with the linear-probing-then-fine-tuning case, which is [[A linear-probed head keeps fine-tuning at zero out-of-distribution error with perfect features]].
- The proposition is the $\operatorname{dist}(\Phi_0,\Phi^\star)=0$ case of [[Out-of-distribution error of fine-tuning is bounded below by feature distortion]], for a head whose alignment error is positive.