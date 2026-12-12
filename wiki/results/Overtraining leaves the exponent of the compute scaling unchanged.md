---
type: result
summary: The loss of overtrained language models follows a power law in training compute whose exponent does not change with the amount of overtraining, so a law fitted at small scale predicts a 32-times-overtrained model's loss within 0.7 per cent.
rigor: empirical
provenance: published
source: "[[gadre2024language]]"
locator: "Section 2.2, Eq. (4), and Section 4, Figure 1"
assumes: ["[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[C4]]", "[[RedPajama]]"]
uses: ["[[Token multiplier]]", "[[Power-law scaling of the loss with parameters, data and compute]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Overtraining small models]]"]
review: draft
---

Over a testbed of 104 transformer language models of 0.011 billion to 6.9 billion parameters, trained on C4, RedPajama or RefinedWeb at [[Token multiplier|token multipliers]] from 5 to 640, the reducible loss against training compute is a [[Power-law scaling of the test loss|power law]] whose exponent does not change as the multiplier grows: in log–log plots the lines of different multipliers are parallel, and only the prefactor moves. A reparameterization of the Chinchilla form at a fixed compute gives this exactly,

$$R(C_{\mathrm{train}}, M) = R_{\infty} + \left(a_{\mathrm{mult}} M^{\eta_{\mathrm{fit}}} + b_{\mathrm{mult}} M^{-\eta_{\mathrm{fit}}}\right) C_{\mathrm{train}}^{-\eta_{\mathrm{fit}}},$$

with the exponent $\eta_{\mathrm{fit}}$ independent of the multiplier and the two bracketed terms shifting the curve with it. A law fitted to the four small configurations of the source's grid search — 0.011 to 0.411 billion parameters, all at a multiplier of 20 — plus the smallest of them at a multiplier of 320, predicts the C4 evaluation loss of a 1.4-billion-parameter model trained on 900 billion RedPajama tokens — 32 times overtrained — to within 0.7 per cent relative error, using 300 times less compute, extrapolating in the size and the multiplier together, and predicts the same law's C4 evaluation loss of a 6.9-billion-parameter compute-optimal model to within the same error (the source writes that second size as `6.7B` once, Section 4).

> [!notation]
> - $C_{\mathrm{train}}$ — the training compute, in FLOPs: the $6\,p\,n$ of a training run.
> - $a_{\mathrm{mult}}$, $b_{\mathrm{mult}}$ — the fitted prefactors of the two terms that shift the curve with the multiplier; the source writes them `a`, `b`.
> - $\eta_{\mathrm{fit}}$ — the fitted exponent of the training compute, equal to half the exponent of the parameter count of the Chinchilla form; the source writes it `\eta`.

```quote
We notice, as implied by Hoffmann et al. [45], for a set of models of different sizes trained with a constant ratio of tokens to parameters, models’ reducible loss $L^{\prime}$ [43, 45] follows a power law ($L^{\prime}=\lambda\cdot C^{-\eta}$) in the amount of training compute $C$. We find that as one increases the ratio of tokens to parameters, corresponding to more over-training, the scaling exponent $\eta$ remains about the same, while the scalar $\lambda$ changes. We explain our observations by reparameterizing existing scaling laws in relation to the amount of over-training. [...] $\displaystyle L(C,M)=E+\left(aM^{\eta}+bM^{-\eta}\right)C^{-\eta},$
```

## Method

The testbed is 104 models from a grid search over width, depth, heads, batch size and warm-up steps, trained with AdamW and a fixed set of hyperparameters tuned only near compute-optimality at a multiplier of 20, then run at multipliers from 5 to 640 on the three corpora (Section 3, Appendix C). The law is fitted by nonlinear least squares to a subset of five runs — the four small model sizes of the grid search at multiplier 20 and the smallest at multiplier 320 — with about 100 A100 hours of compute (Section 3.3, Table 1). The extrapolation is tested on the 1.4-billion, 900-billion-token run, which the fit's own runs are 300 times cheaper than, and on the 6.9-billion compute-optimal run; both are trained on RedPajama and evaluated on the C4 evaluation set, as the source states (Sections 3 and 4). The relative error of the loss prediction stays low across the testbed (Section 4, Figures 1 and 5).

## Remarks

- The source notes that multipliers other than 20 — such as 10, 40 and 80 — all give points near the frontier of its runs, so the compute-optimal multiplier may lie in a range rather than take one value, while a multiplier of 5 scales unreliably (Section 4, Figure 9).
- The reparameterization assumes equal exponents in the parameter and data terms for its main form, but the source shows in Appendix B that the conclusion — the exponent constant in the multiplier, the prefactor moving — survives unequal exponents.
- The source reads the constant exponent as empirical: the parallel lines of Figure 2 are an observation over multipliers of 20 to 640 on four model configurations, and the analytic form that predicts them is a reparameterization of a fitted law, not a derivation from a theory of overtraining.
- The fitted constants depend on the training distribution: the source fits separate laws per evaluation set and reports low prediction error on all three corpora (Section 4, Figure 5).
- The source writes the loss as `L`, the parameter count as `N`, the tokens as `D` and the compute as `C`, and its fitted constants as `E`, `a`, `b` and `\eta`; this note writes the loss $R$, the sizes $p$ and $n$, the compute $C_{\mathrm{train}}$, the prefactors $a_{\mathrm{mult}}$ and $b_{\mathrm{mult}}$, and the exponent `\eta` as $\eta_{\mathrm{fit}}$, because $\eta$ is the learning rate throughout the wiki. Its `E`, the irreducible loss of the validation domain, is the $R_\infty$ of [[Power-law scaling of the test loss]].