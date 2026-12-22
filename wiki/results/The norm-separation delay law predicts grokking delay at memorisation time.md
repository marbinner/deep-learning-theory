---
type: result
summary: For modular addition under AdamW, a norm-separation formula fitted after memorisation predicts the grokking delay with 34.6% mean absolute error over 60 seeds at modulus 97.
rigor: empirical
provenance: published
source: "[[khanh2026norm]]"
locator: "Abstract; Theorems 3.2, 3.6 and 3.8; Section 5.4, Algorithm 1 and calibration"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Cross-entropy loss]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
shows: ["[[Grokking]]"]
supports: ["[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]"]
about: ["[[Grokking]]"]
review: draft
---

> [!notation]
> - $T$ — a training step count, with subscripts mem and grok marking the first steps at which training accuracy reaches 99% and validation accuracy exceeds 99%.
> - $V$ — the squared parameter norm, with subscripts mem and post naming the norm at memorisation and the estimated post-grokking floor.
> - $\gamma$ — the effective contraction rate of the squared norm after memorisation, with subscript eff and a hat for its fitted value.
> - $A$, $\rho$, $C$ — constants of the fitted exponential norm trajectory $V_t\approx A\rho^t+C$, with hats for the fitted values.
> - $\hat T$ — the predicted delay $T_{\mathrm{grok}}-T_{\mathrm{mem}}$.

The source states a norm-separation delay law under regularised first-order optimisation: the delay is of the order of $\log(\lVert\theta_{\mathrm{mem}}\rVert^2/\lVert\theta_{\mathrm{post}}\rVert^2)$ divided by the effective contraction rate $\gamma_{\mathrm{eff}}$, with norm separation as a necessary condition. On the [[Modular addition task|modular addition task]] with a one-layer transformer trained by [[AdamW]] with [[Weight decay (definition)|weight decay]] and the [[Cross-entropy loss|cross-entropy loss]], it proposes a predictor at $T_{\mathrm{mem}}$: measure $V_{\mathrm{mem}}$ when training accuracy reaches 99%, fit an exponential to the norm over the next 50–100 updates for $\hat\gamma_{\mathrm{eff}}$ and the post-grokking floor $\hat V_{\mathrm{post}}$, and predict $\hat T=\hat\gamma_{\mathrm{eff}}^{-1}\log(V_{\mathrm{mem}}/\hat V_{\mathrm{post}})$. On 60 seeds at modulus 97, learning rate $10^{-3}$ and weight decay 1, the source reports 34.6% mean absolute error (median 33.2%, bootstrap 95% interval 30.0–39.4%), with overestimation in 57 of 60 seeds. The predictor uses a fitted post-memorisation trajectory and a norm floor that the authors say may need a pilot run on a task with unknown structure, so it is not a pre-interpolation prediction on a new task without fitting.

```quote
and establish the Norm-Separation Delay Law: $T_{\text{grok}}-T_{\text{mem}}=\Theta(\gamma_{\text{eff}}^{-1}\log(\|\theta_{\text{mem}}\|^{2}/\|\theta_{\text{post}}\|^{2}))$, where $\gamma_{\text{eff}}$ is the effective contraction rate of the optimiser ($\gamma_{\text{eff}}=\eta\lambda$ for SGD, $\gamma_{\text{eff}}\geq\eta\lambda$ for AdamW). [...] We further derive a practical three-input prediction algorithm that estimates grokking delay at memorisation time with 34.6% mean absolute error (bootstrap 95% CI: $[30.0\%,39.4\%]$, $N=60$ seeds), enabling principled early stopping and hyperparameter control. [...] Across all 60 seeds, the formula $\hat{T}_{\Delta}=\hat{\gamma}_{\mathrm{eff}}^{-1}\log(V_{\mathrm{mem}}/\hat{V}_{\mathrm{post}})$ achieves a mean absolute error of 34.6% (median 33.2%; bootstrap 95% CI: $[30.0\%,\,39.4\%]$, $10{,}000$ resamples). [...] Algorithm 1 requires a 50-100 step window after $T_{\mathrm{mem}}$ for the exponential fit. [...] The algorithm is calibrated on modular arithmetic with the specific hyperparameters of Table 2; for tasks where the Fourier-circuit structure is unknown, $\hat{V}_{\mathrm{post}}$ may require an alternative estimator (e.g., a short pilot run with strong regularisation to find the norm floor).
```

## Method

The primary experiments train a one-layer transformer with embedding dimension 128, four attention heads and feed-forward dimension 512 on modular addition modulo 97 with half of the pairs as training data, using AdamW at learning rate $10^{-3}$, weight decay 1, batch size 512 and at most 50,000 steps. The source also reports 293 runs across weight decay, learning rate, modulus, modular multiplication and sparse parity; its main empirical predictor is evaluated on 60 seeds at modulus 97, learning rate $10^{-3}$, weight decay 1 and the standard three-token input sequence.

At $T_{\mathrm{mem}}$, when training accuracy reaches 99%, the procedure measures $V_{\mathrm{mem}}$, fits $V_t\approx A\hat\rho^t+\hat C$ over the next 50–100 updates, sets $\hat\gamma_{\mathrm{eff}}=1-\hat\rho$ and $\hat V_{\mathrm{post}}=\hat C$, and predicts $\hat T=\hat\gamma_{\mathrm{eff}}^{-1}\log(V_{\mathrm{mem}}/\hat V_{\mathrm{post}})$. It also recommends setting a budget of $1.5\hat T$; the paper reports that the prediction overestimates the actual delay in 57 of 60 seeds and lies within a factor of two in all 60.

The theoretical delay law is proved for regularised stochastic gradient descent under $L$-smoothness, a vanishing training gradient on the interpolation manifold, and the learning-rate bound $\eta\leq\lambda/L$; the paper states that AdamW's effective rate is larger than $\eta\lambda$ and estimates the amplification factor empirically. Norm separation is stated as necessary for a positive delay under the contraction regime, and the sparse-parity runs show the opposite norm ordering and no delay.

## Remarks

- The prediction is made after the training set is essentially interpolated (99% training accuracy) and uses the next 50–100 updates to fit the rate and floor; it is not a measurement taken before interpolation.
- The source states that the rate and post-grokking norm floor are fitted in the same setting and that a task whose generalizing solution is unknown may need a pilot estimator for $\hat V_{\mathrm{post}}$. The predictor is not validated across moduli or architectures as a predictor in the evaluated table.
- The source's abstract gives the logarithmic norm dependence up to constant factors under its regularised-dynamics assumptions; the numerical prediction uses the empirical rate and floor.
- This result is not listed as support for [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]. In 15 runs on sparse parity the norm grows after memorisation and there is no delay (Section 4.8). The source counts this as a confirmed prediction of clause (c) of that account, but in these runs the network fits the training set and generalizes at the same time, so there is no delay to explain. For weight decay 2, three of ten seeds grok after about 44,000 steps, while the squared norms given for that weight decay are about equal at memorisation and after it (599 and 602, Table 3). Clause (c) excludes such a case. The table does not say over which seeds the norms are taken.
