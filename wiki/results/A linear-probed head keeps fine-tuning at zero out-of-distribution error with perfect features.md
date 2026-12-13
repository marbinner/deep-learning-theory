---
type: result
summary: With perfect pretrained features, initializing the head at the linear-probing solution keeps fine-tuning at zero out-of-distribution error at every time.
rigor: proved
kind: proposition
provenance: published
source: "[[kumar2022fine]]"
locator: "Proposition 3.7"
assumes: ["[[Linear feature extractor with a linear head (definition)]]", "[[Fine-tuning (definition)]]", "[[Linear probing (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Noiseless linear target]]", "[[Training span narrower than the input dimension]]", "[[Out-of-distribution data outside the training span]]", "[[Perfect pretrained features]]", "[[Non-degenerate overlap of the true feature space with the data]]"]
quantity: ["[[Out-of-distribution risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Fine-tuning theory]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Take the setting of [[Out-of-distribution error of fine-tuning is bounded below by feature distortion]] with [[Perfect pretrained features]], [[Out-of-distribution data outside the training span]] and [[Non-degenerate overlap of the true feature space with the data]]. Run [[Linear probing (definition)|linear probing]] first, let $v_{\mathrm{lp}}^\infty$ be the head it converges to, and then start [[Fine-tuning (definition)|fine-tuning]] from that head instead of a random one.

Then the parameters do not move, and the out-of-distribution risk is zero at every time:

$$R_{\mathrm{ood}}\bigl(v_{\mathrm{ft}}(t),\Phi_{\mathrm{ft}}(t)\bigr) = 0 \qquad \text{for every } t \ge 0 .$$

```quote
Suppose we have perfect pretrained features $B_{0}=UB_{\star}$ for some rotation $U$. Let $R_{0}=\mbox{rowspace}(B_{0})$. Under the non-degeneracy conditions $\cos\theta_{\mathsf{max}}(R_{0},S)\neq 0,\cos\theta_{\mathsf{max}}(R_{0},S^{\perp})\neq 0$:

$$\forall t,L_{\mathsf{ood}}({B_{\mathsf{ft}}}(t)^{\top}{v_{\mathsf{ft}}}(t)) >0,\quad \text{if } v_{0}\sim\mathcal{N}(0,\sigma^{2}I) \text{ is randomly initialized (FT)},$$

$$\forall t,L_{\mathsf{ood}}({B_{\mathsf{ft}}}(t)^{\top}{v_{\mathsf{ft}}}(t)) =0,\quad \text{if } v_{0} \text{ is initialized to } {v_{\mathsf{lp}}^{\infty}} \text{ (LP-FT)}.$$
```

> [!notation]
> - $v_{\mathrm{lp}}^\infty$ — the head that linear probing converges to.

## Proof

In the source, Appendix A.7. [[Linear probing with perfect pretrained features has zero out-of-distribution error]] gives $\Phi_0^\top v_{\mathrm{lp}}^\infty = \Phi^{\star\top}v^\star$, so both gradients of the training loss vanish at $(v_{\mathrm{lp}}^\infty,\Phi_0)$ and gradient flow stays there.

## Remarks

- This is the two-step procedure the source calls LP-FT: linear probing to find the head, then fine-tuning all parameters.
- The result needs perfect features. The source says that with imperfect features, except in very special cases, there is no closed form for the fine-tuning iterates, and that it was not able to show an upper bound on their out-of-distribution error (Section 3.4).