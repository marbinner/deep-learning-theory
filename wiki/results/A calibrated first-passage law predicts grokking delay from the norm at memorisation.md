---
type: result
summary: Under AdamW on modular addition, a first-passage law calibrated on one cell predicts held-out grokking delays with MAPE 17.7% across hyperparameters and 23.3% across task scales, using the norm at memorisation.
rigor: empirical
provenance: published
source: "[[khanh2026firstpassage]]"
locator: "Abstract; Section 3; Section 5.2; Appendix G"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Cross-entropy loss]]", "[[Full-batch training]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]", "[[Multilayer perceptron]]"]
unreported: [initialization]
shows: ["[[Grokking]]"]
supports: ["[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]", "[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
about: ["[[Grokking]]"]
review: draft
---

> [!notation]
> - $T_{\mathrm{mem}}$ — the first step at which training accuracy reaches at least 0.99.
> - $T_{\mathrm{grok}}$ — the first step at which validation accuracy reaches at least 0.99.
> - $V_t$ — the squared parameter norm $\lVert\theta_t\rVert^2$.
> - $V_{\mathrm{mem}}$, $V_\star$ — the squared norm at $T_{\mathrm{mem}}$ and the architecture-dependent threshold fitted to the validation transition.
> - $\kappa_{\mathrm{LL}}$ — the empirical AdamW correction factor in the contraction rate $2\kappa_{\mathrm{LL}}\eta\lambda$.
> - $\varepsilon$ — the small constant added to the AdamW denominator.
> - $r$ — the fitted decay rate of $\log V_t$ after memorisation.

Train a model on the [[Modular addition task|modular addition task]] with [[AdamW]], [[Weight decay (definition)|weight decay]] $\lambda$, learning rate $\eta$ and the [[Cross-entropy loss|cross-entropy loss]]. The source treats the grokking delay as a first-passage time for the squared parameter norm $V_t$ to contract from $V_{\mathrm{mem}}$, measured at training accuracy 0.99, to a threshold $V_\star$ at which validation accuracy transitions, and writes

$$T_{\mathrm{grok}}-T_{\mathrm{mem}}\approx\frac{1}{2\kappa_{\mathrm{LL}}\eta\lambda}\log\frac{V_{\mathrm{mem}}}{V_\star}.$$

Calibrating $\kappa_{\mathrm{LL}}=0.252$ and $V_\star=2501$ as medians on the headline hyperparameter cell (modulus 97, learning rate $10^{-3}$, weight decay 1), which contains 10 unique runs (3 one-layer-transformer modular-addition runs, 4 MLP modular-addition runs and 3 one-layer-transformer modular-multiplication runs), with 9 runs qualifying for $\kappa_{\mathrm{LL}}$, predicts delays on 26 held-out hyperparameter runs with MAPE 17.7% over a $41\times$ delay range, on 34 held-out runs adding MLP runs at other weight-decay cells with MAPE 18.0%, and on 46 held-out runs adding task scales $p\in\{53,67,89,113\}$ with MAPE 23.3%. The correction factor and threshold are not universal constants: the source reports different factor values across architectures and a structured residual with modulus. The law requires $V_{\mathrm{mem}}$ at memorisation and is not a prediction from before interpolation; its one-cell-calibrated constants transfer to an MLP architecture and other task scales with larger, structured error (18.0% across architectures, 23.3% across task scales, 67% at $p=53$), and the functional form of $V_\star$'s task-scale dependence is not pinned down.

```quote
Calibrating $\kappa_{\rm train}=0.252$ and $V_{\star}^{\rm train}=2501$ on the headline cell, we predict $T_{\rm grok}$ on held-out runs. [...] The law generalises in three nested tiers (App. G.2, Table 1): hyperparameter ($\eta,\lambda$ at fixed $p$, arch) gives MAPE $\mathbf{17.7\%}$ on $26$ runs spanning a $41\times$ delay range, comparable to the within-cell stochastic floor of $\sim\!20\%$; cross-architecture (1L $\to$ MLP at $p=97$) gives $18.0\%$ on $34$ runs; cross-task scale (varying $p$) gives $23.3\%$ on $46$ runs spanning $43.5\times$. [...] It does not establish a fully ahead-of-training prediction (Method B still requires per-run $V_{\rm mem}$, observable at memorisation), nor does it pin down a definitive functional form for $V_{\star}$’s task-scale dependence (only $5$ task-scale values were tested).
```

## Method

The model is a one-layer transformer with embedding dimension 128, four attention heads and feed-forward dimension 512 (about 220,000 parameters at modulus 97), with a two-layer MLP and two-layer transformer variants for the cross-architecture check. Training is full-batch AdamW with $\beta_1=0.9$, $\beta_2=0.999$, $\varepsilon=10^{-8}$ and key hyperparameters $\eta=10^{-3}$ and $\lambda=1$ at the calibration cell, which contains 10 unique runs (3 one-layer-transformer modular-addition runs, 4 MLP modular-addition runs and 3 one-layer-transformer modular-multiplication runs), with 9 runs qualifying for $\kappa_{\mathrm{LL}}$. For each run the source records the squared norm, fits $\log V_t$ linearly over the post-memorisation window to obtain the empirical rate $r_{\mathrm{empirical}}$, defines $\kappa_{\mathrm{LL}}=r_{\mathrm{empirical}}/(2\eta\lambda)$, and uses $V_\star$ as the median norm at which validation accuracy first reaches 0.50 across the calibration runs. The full sweeps include $\lambda\in[0.01,2]$, $\eta\in[10^{-4},2\times10^{-3}]$ and $p\in\{53,67,89,97,113\}$; the held-out test runs exclude the calibration cell ($p=97$, $\eta=10^{-3}$, $\lambda=1$) and $\lambda=0.01$, which does not grok within the budget.

The paper's Propositions 1–2 give a contraction-time upper and lower bound for stochastic gradient descent with weight decay in a small-gradient regime; the authors state that AdamW does not meet the assumptions and that the factor $\kappa_{\mathrm{LL}}$ is measured rather than derived. The angular threshold and causal tests are separate from the delay law: the source reports 0/6 grokking runs within 30,000 steps when the norm is frozen (three runs) or weight decay removed (three runs) at $T_{\mathrm{mem}}$, against 3/3 baseline runs that grok after 2,000 to 4,000 steps. A budget cannot tell a prevention from a long delay: [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]] finds that a network held at a high norm groks when it is trained for long enough.

## Remarks

- The prediction is made at $T_{\mathrm{mem}}$, when training accuracy reaches 0.99; the source explicitly says it is not a fully ahead-of-training prediction and that the held-out validation still uses the per-run $V_{\mathrm{mem}}$.
- The clean-SGD propositions do not prove the AdamW law. The source reports that $\kappa_{\mathrm{LL}}$ varies about two-fold between architectural variants and that a first-principles derivation from the AdamW hyperparameters is open.
- The calibration cell is one modulus, learning rate and weight decay; the authors report that the cross-task residual concentration at small modulus indicates task-scale dependence of $V_\star$ that is not pinned down.
- The source reports sparse parity as a setting without norm separation, where the delay is zero, but the predictive law is not evaluated as a predictor there.
- For [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] the source shows two things. Six runs with a frozen norm or without weight decay after memorisation do not generalize within 30,000 steps (Section 6.5). And at modulus 97 the squared norm at the transition stays between about 2,100 and 2,500 when the weight decay goes from $0.5$ to $2$; it is about 1,160 at modulus 53 and 3,390 at modulus 113 (Appendix J, Table 3). One experiment of the source does not fit a delay set by the norm alone: multiplying all weights by $0.9$ at memorisation does not bring grokking forward in three seeds (Section 6.5 and Appendix E.10; compare [[A one-shot change of the weight norm leaves the grokking time of an MLP nearly unchanged]]). [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]] finds with a larger budget that a high norm delays grokking and does not prevent it.
- The source does not agree with itself on what sets the delay. Appendix E.10 calls the contraction of the norm the slower of the two changes, the one that limits the rate. Section 5.3 and Appendix J find that the norm contracts about four times faster than the direction of the parameters settles, and Appendix J calls the delay limited by the direction.
