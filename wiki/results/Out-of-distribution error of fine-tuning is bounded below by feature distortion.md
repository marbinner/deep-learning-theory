---
type: result
summary: In an overparameterized linear model, the out-of-distribution error of fine-tuning is bounded below by a term that grows with the misalignment of the initial head.
rigor: proved
kind: theorem
provenance: published
source: "[[kumar2022fine]]"
locator: "Theorem 3.3"
assumes: ["[[Linear feature extractor with a linear head (definition)]]", "[[Fine-tuning (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Training span narrower than the input dimension]]", "[[Out-of-distribution data outside the training span]]", "[[Pretrained feature extractor close to the true one]]", "[[Random or zero initialization of the head]]", "[[Pretrained features overlap the directions outside the training data]]"]
independent-of: [target]
quantity: ["[[Out-of-distribution risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Fine-tuning theory]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Take the [[Linear feature extractor with a linear head (definition)|linear feature extractor and head]] $f_{v,\Phi}(x) = v^\top \Phi x$, trained by [[Fine-tuning (definition)|fine-tuning]] under [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]], from a [[Pretrained feature extractor close to the true one|pretrained extractor close to the true one]] and a [[Random or zero initialization of the head|random or zero head]]. The theorem is stated in terms of optimal parameters $v^\star, \Phi^\star$ with the target direction $w^\star = \Phi^{\star\top} v^\star$; the source notes that the theorem does not require the labels to be well-specified by them (its Section 3.1), so no condition on the labels is assumed. Let the training inputs $X \in \mathbb{R}^{n \times d}$, with $X \neq 0$, span a subspace $\mathcal{S}$ of dimension $\rho$ with $1 \le \rho < d - \kappa$, as [[Training span narrower than the input dimension|the overparameterized regime fixes]]. Let the out-of-distribution inputs satisfy [[Out-of-distribution data outside the training span]], with second moment $\Sigma$. Write $\mathcal{R}_0$ for the row space of $\Phi_0$ and $\mathcal{R}^\star$ for that of $\Phi^\star$, and suppose that $\cos\theta_{\max}(\mathcal{R}_0,\mathcal{S}^\perp) > 0$, where $\theta_{\max}$ is the [[Largest principal angle|largest principal angle]].

Then for every $t \ge 0$ the out-of-distribution risk of the fine-tuning iterates satisfies

$$\sqrt{R_{\mathrm{ood}}\bigl(v_{\mathrm{ft}}(t),\Phi_{\mathrm{ft}}(t)\bigr)} \;\ge\; \sqrt{\sigma_{\min}(\Sigma)}\left(\frac{\cos\theta_{\max}(\mathcal{R}_0,\mathcal{S}^\perp)}{\sqrt{\kappa}}\,\frac{\min(\alpha,\alpha^2/\lVert w^\star\rVert_2)}{(1+\lVert w^\star\rVert_2)^2} - \operatorname{dist}(\Phi_0,\Phi^\star)\right),$$

where

$$\alpha^2=\bigl\lvert (v_0^\top v^\star)^2-(v^{\star\top}v^\star)^2\bigr\rvert$$

is the alignment error of the initial head, $w^\star = \Phi^{\star\top} v^\star$ is the target direction, and $\sigma_{\min}(\Sigma)$ is the smallest singular value of $\Sigma$.

```quote
In the overparameterized linear setting, let $S^{\perp}=\mbox{rowspace}(X)^{\perp}$, $R_{0}=\mbox{rowspace}(B_{0})$, and $v_{\star},B_{\star}$ be the optimal parameters with $w_{\star}=B_{\star}v_{\star}$. If $\cos\theta_{\mathsf{max}}(R_{0},S^{\perp})>0$, then for all time steps $t$, the OOD error of the fine-tuning iterates $({B_{\mathsf{ft}}}(t),{v_{\mathsf{ft}}}(t))$ is lower bounded: [...] where $\varphi^{2}=\lvert(v_{0}^{\top}v_{\star})^{2}-(v_{\star}^{\top}v_{\star})^{2}\rvert$ is defined to be inital head alignment error and $\epsilon\geq d(B_{0},B_{\star})$ is the error in the pretrained feature extractor.
```

> [!notation]
> - $\mathcal{R}_0$ — the row space of the pretrained feature extractor.
> - $\mathcal{R}^\star$ — the row space of the true feature extractor.
> - $\alpha$ — the alignment error of the initial head with the true head.
> - $w^\star$ — the target direction.
> - $\sigma_{\min}(\Sigma)$ — the smallest singular value of the second moment of the out-of-distribution inputs.
> - $v_{\mathrm{ft}}(t)$, $\Phi_{\mathrm{ft}}(t)$ — the head and the feature extractor of fine-tuning.

## Proof

In the source, Appendix A.2. The proof uses the balancedness invariant $v_0v_0^\top-\Phi_0\Phi_0^\top=v_{\mathrm{ft}}(t)v_{\mathrm{ft}}(t)^\top-\Phi_{\mathrm{ft}}(t)\Phi_{\mathrm{ft}}(t)^\top$ (Lemma A.4 of the source): because the head and the extractor move together, a head that moves towards $v^\star$ forces the extractor to distort the features on the training span, and a head that stays far from $v^\star$ leaves the directions outside the span wrong.

## Remarks

- The source writes the alignment error as `\varphi`, the target direction as `w_*`, the smallest singular value as `\sigma_{\min}(\Sigma)` and the time as `t`. This note writes $\alpha$ because $\varphi$ is the activation function of the wiki.
- The bound is positive when the alignment error is positive and the feature extractor is close enough to the true one; it is not positive for every parameter setting, because the two error terms can cancel.
- The source states the bound for every error term no smaller than $\operatorname{dist}(\Phi_0,\Phi^\star)$, writing the term as `$\epsilon$` with `$\epsilon\geq d(B_{0},B_{\star})$`. The formula above takes that term equal to the distance, the smallest value the source allows, and is therefore the strongest instance of its inequality.
- The statement is for all times, so no early stopping along the fine-tuning trajectory avoids the bound. The source says more: with perfect features the error is positive, which is [[Fine-tuning with perfect pretrained features and a random head has positive out-of-distribution error]].