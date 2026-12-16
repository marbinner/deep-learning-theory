---
type: result
summary: A rank-r < d linear input bottleneck forces at least d-r noise-recovery error and an induced clean-image denoising floor of sigma_t^2(d-r) for noise prediction, while direct image prediction retains bounded optimal risk.
rigor: proved
kind: corollary
provenance: published
source: "[[kang2026noise]]"
locator: "Theorem 1 and Corollary 2"
about: ["[[Diffusion models]]"]
assumes: ["[[A linear input bottleneck of rank r]]", "[[Gaussian noising of a data distribution]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm]
architectures: ["[[Diffusion models]]"]
review: draft
---

Let $X_1 \in \mathbb{R}^d$ be clean data with finite second moment and let $Y_t = X_1 + \sigma_t\varepsilon$ at a fixed interior time $t$, with standard Gaussian noise $\varepsilon$ independent of $X_1$. Suppose the architecture sees the noisy input only through [[A linear input bottleneck of rank r|a deterministic rank-$r$ linear encoder]] $A$, with $r<d$, and let $g_{\varepsilon,t}$ range over measurable decoders from $\mathbb{R}^r$ to $\mathbb{R}^d$ with finite squared risk. Then at every noise level the optimal noise-recovery risk is at least $d-r$, and

$$\inf_{g_{\varepsilon,t}}\mathbb{E}\bigl\lVert \varepsilon - g_{\varepsilon,t}(AY_t)\bigr\rVert^2 = (d-r) + O(\sigma_t^{-2}), \qquad \sigma_t \to \infty.$$

For the induced clean-image estimator $\widehat{X}_1^{(\varepsilon)}(Y_t) = Y_t - \sigma_t g_{\varepsilon,t}(AY_t)$ the same bound becomes

$$\inf_{g_{\varepsilon,t}}\mathbb{E}\bigl\lVert \widehat{X}_1^{(\varepsilon)}(Y_t) - X_1\bigr\rVert^2 = \sigma_t^2(d-r) + O(1), \qquad \sigma_t \to \infty,$$

and the discarded directions contribute at least $\sigma_t^2(d-r)$ at every noise level. Under the same bottleneck, the optimal risk of directly predicting $X_1$ from $AY_t$ remains bounded uniformly in the noise level.

> [!notation]
> - $g_{\varepsilon,t}$ — the decoder used as a noise predictor on the encoded input $AY_t$.
> - $\widehat{X}_1^{(\varepsilon)}$ — the clean-image estimate $Y_t - \sigma_t g_{\varepsilon,t}(AY_t)$ induced by a noise predictor.

```quote
Under the assumptions of Theorem 1, the induced clean-image estimate $\widehat{X}_{1}^{(\varepsilon)}(Y_{t})=Y_{t}-\sigma_{t}f_{\varepsilon,t}(AY_{t})$ satisfies

$$\inf_{f_{\varepsilon,t}\in\mathcal{F}}\mathbb{E}\|\widehat{X}_{1}^{(\varepsilon)}(Y_{t})-X_{1}\|^{2}=\sigma_{t}^{2}(d-r)+O(1),\qquad\sigma_{t}\to\infty.$$

(6)

The discarded directions therefore contribute at least $\sigma_{t}^{2}(d-r)$ to denoising error at every noise level, making their effect more severe at higher noise even with the best possible decoder.
The optimal denoising risk for image prediction under the same bottleneck remains bounded at every noise level.
```

## Proof

The source proves Theorem 1 in Appendix A.1.1 by projecting onto the retained and discarded directions of $A$: the discarded noise component is independent of $AY_t$ and has expected squared norm $d-r$, giving the floor, while the retained component has risk decreasing at rate $\sigma_t^{-2}$. Corollary 2 follows by multiplying the noise-recovery risk by $\sigma_t^2$, since $\widehat{X}_1^{(\varepsilon)}-X_1 = \sigma_t(\varepsilon - g_{\varepsilon,t}(AY_t))$. The bounded risk of image prediction follows because $\mathbb{E}[X_1\mid AY_t,t]$ has risk at most the variance of $X_1$.

## Remarks

- The result uses a fixed interior time and squared loss; the source states that the corresponding high-noise expansion is in $\sigma_t \to \infty$.
- The floor applies to any predictor that sees the noisy input only through the rank-$r$ linear projection, regardless of nonlinear computation applied afterwards, because the source includes all subsequent computation, including attention and the output projection, in the unrestricted decoder (Section 3.1).
- The source's JiT experiments on ImageNet-256 report measured denoising losses close to the predicted floor for noise prediction under a $768 \to 128 \to 768$ patch embedding, and show that output preconditioning can attenuate or cancel the discarded-noise term (Section 4.1 and Figure 2).
