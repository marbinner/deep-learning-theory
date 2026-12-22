---
type: result
summary: On modular addition, normalised representation spectral entropy collapses before grokking and a fitted power law forecasts remaining time with 4.1% pooled MAPE from post-memorisation points.
rigor: empirical
provenance: published
source: "[[khanh2026entropy]]"
locator: "Abstract; Sections 5, 8 and 9; Corollary 1 and Figure 6"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Cross-entropy loss]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
shows: ["[[Grokking]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
about: ["[[Grokking]]"]
review: draft
---

> [!notation]
> - $\tilde H(t)$ — the normalised spectral entropy of the penultimate-layer representation covariance matrix.
> - $\tilde H^\star$ — the empirical threshold at which $\tilde H$ crosses before grokking.
> - $T$ — a training step count, with subscript grok marking the step at which test accuracy rises to near one.
> - $\Delta$ — the difference operator, as in the remaining time $\Delta T(t)=T_{\mathrm{grok}}-t$.
> - $C_1$, $\gamma$, $C_2$ — fitted constants of the power-law predictor.

On the [[Modular addition task|modular addition task]] modulo 97 with 20% training data, a one-layer transformer of embedding dimension 128, four attention heads and feed-forward dimension 512, trained by [[AdamW]] with learning rate $10^{-3}$, weight decay 1, batch size 512 and the [[Cross-entropy loss|cross-entropy loss]], the source monitors the normalised spectral entropy $\tilde H(t)$ of the penultimate-layer representation covariance on a fixed 512-example training probe. It reports that $\tilde H$ falls below an empirical threshold near $0.609$ before test accuracy rises in 10/10 seeds, with a mean lead of 1,020 steps, and that the threshold is about 0.589–0.605 for three modular operations and 0.655 for $S_5$ permutation composition. On the pre-grokking trajectories it fits

$$\Delta T(t)=C_1\bigl(\tilde H(t)-\tilde H^\star\bigr)^{\gamma}+C_2$$

with $C_1=2.45\times10^{5}$, $\gamma=1.65$ and $R^2=0.543$, reporting online forecasting MAPE 4.1% and mean advance warning 12,370 steps; fitting the power law on all but one seed gives final-step MAPE 3.21%. The reported measurements are from the post-memorisation phase, not before interpolation, and the predictor is fitted to the task's trajectories with a setting-specific threshold.

```quote
(ii) Empirical: Across three modular-arithmetic tasks and 10 random seeds, $\tilde{H}$ collapses below $\tilde{H}^{*}\approx 0.609$ in every run, on average 1,020 steps before generalisation occurs (95% Clopper–Pearson CI for universality: $[69.2\%,100\%]$). [...] (iv) Predictive: The remaining training time until grokking follows a power law $\Delta T=C_{1}(\tilde{H}-\tilde{H}^{*})^{\gamma}+C_{2}$ ($R^{2}=0.543$, $\gamma=1.65$), enabling online forecasts with mean absolute percentage error of $4.1\%$ ($95\%$ predictive interval $\pm 6{,}000$ steps) and a mean lead time of $12{,}370$ steps.
```

## Method

The model is a one-layer transformer with embedding dimension 128, four attention heads and feed-forward dimension 512 trained on input sequences $[a,b,=]$. The primary task is modular addition modulo 97 with 1,881 training pairs and 20% training fraction; the source repeats the comparison on modular multiplication and subtraction and on $S_5$ permutation composition. Training uses AdamW with $\eta=10^{-3}$, $(\beta_1,\beta_2)=(0.9,0.98)$, weight decay 1, batch size 512 and at most 50,000 steps. Every 200 steps it draws a fixed probe set of 512 training examples, computes the covariance of the penultimate representations in float64 and evaluates $\tilde H$ from its eigenvalues.

The paper defines the pre-grokking phase by training accuracy at least 0.95 and $t<T_{\mathrm{grok}}$, so the entropy trajectory and the power-law fit are measured after the training set is nearly fitted. The source fits the power law to all $(t,\tilde H(t),T_{\mathrm{grok}})$ triples from grokked runs, reports an $R^2$ of 0.543 and a predictive interval near $\pm6{,}000$ steps because of seed variation, and reports leave-one-out fits on the ten seeds. The intervention mixes penultimate representations with a cyclic shift at mixing weight 0.1 and reports a delay of 5,020 steps, with an extended norm-matched control giving a delay of 8,304 steps.

## Remarks

- The authors name side effects of the mixing that they did not rule out, such as changed gradients through the mixed representations and changed second-moment estimates of AdamW, and call them plausible confounders of the measured delay.
- The entropy measurements begin at training accuracy at least 0.95; they are not measurements taken before interpolation, and the predictor uses a threshold and power-law constants fitted to the same task and seeds.
- The paper states that $\tilde H^\star$ is task-specific and does not claim it is universal across architectures, and that the fit leaves about 45% of the variance in the remaining time unexplained.
- The source's online MAPE of 4.1% is for a pooled fit near the transition, while the residual spread is about 3,000 steps (median relative error 21%) and the predictive interval is near $\pm6{,}000$ steps; the leave-one-out final-step MAPE of 3.21% is measured at the last pre-grokking evaluation, not at an early step.
- Against [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]], the source reports that the norm grows, levels off, and is high when the test accuracy is high (Section 3.2, Figures 1C and 5). The text gives no values for the norm. For a one-layer transformer at the same modulus and weight decay, [[khanh2026norm]] and [[khanh2026firstpassage]], by the same author group, report that the norm falls before the transition. They train on 50% and 40% of the pairs, and this paper on 20%. The papers do not explain the difference.
- The order found here, first a more concentrated representation and then the rise of the test accuracy, is what [[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]] expects. It is not listed as support, because the entropy measures how concentrated the representation is and not whether it has the structure of the task: in a multilayer perceptron it collapses without grokking (Sections 12 and 13).
