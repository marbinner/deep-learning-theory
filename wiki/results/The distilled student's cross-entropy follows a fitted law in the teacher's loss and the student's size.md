---
type: result
summary: For distilled transformer language models on C4, the student's cross-entropy follows the teacher's cross-entropy through a broken power law, times a power law in the student's size and distillation tokens, to within about 1% relative error.
rigor: empirical
provenance: published
source: "[[busbridge2025distillationlaws]]"
locator: "Equation 8, Section 4.3, Section 4.4"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Knowledge distillation (definition)]]", "[[The objective is pure distillation at temperature one]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Distillation scaling laws]]"]
review: draft
---

For [[Transformers|transformer]] language models of 143 million to 12.6 billion non-embedding parameters, trained on the English subset of C4 from a few billion to 512 billion tokens, the student's validation cross-entropy under the data, $L_{\mathrm{S}}$, is predicted by

$$L_{\mathrm{S}}(N_{\mathrm{S}}, D_{\mathrm{S}}, L_{\mathrm{T}}) = L_{\mathrm{T}} + \frac{1}{L_{\mathrm{T}}^{c_0}} \left(1 + \left(\frac{L_{\mathrm{T}}}{\widetilde{L}_{\mathrm{S}}\, d_1}\right)^{1/f_1}\right)^{-c_1 f_1} \left(\frac{A}{N_{\mathrm{S}}^{\alpha'}} + \frac{c_2}{D_{\mathrm{S}}^{\beta'}}\right)^{\gamma'},$$

where $N_{\mathrm{S}}$ is the number of the student's non-embedding parameters, $D_{\mathrm{S}}$ the number of tokens it is distilled on, $L_{\mathrm{T}}$ the cross-entropy of the teacher (estimated by the supervised scaling law of [[Neural scaling laws]] for a teacher of $N_{\mathrm{T}}$ parameters trained on $D_{\mathrm{T}}$ tokens), and $\widetilde{L}_{\mathrm{S}}$ the cross-entropy the student would reach if trained on the same $D_{\mathrm{S}}$ tokens in the supervised way; $A$ and $c_2$ are fitted coefficients, and $\{c_0, c_1, d_1, f_1, \alpha', \beta', \gamma'\}$ are the positive coefficients of the paper, fitted on the runs of the paper. The fitted law and the supervised law of the same paper fit the observations at the level of $\lesssim 1\%$ relative prediction error, including when extrapolated from weaker to stronger models.

```quote
Together, we propose that student cross-entropy follows a broken power law in $L_{T}$ and a power law in $N_{S}$ and $D_{S}$: [...] where $\{c_{0},c_{1},d_{1},f_{1},\alpha^{\prime},\beta^{\prime},\gamma^{\prime}\}$ are positive coefficients to be fitted following the procedure outlined in Section F.2 on the data produced in Section 4.2. [...] Our supervised and distillation scaling laws fit the observations at the level of $\lesssim 1\%$ relative prediction error, including when extrapolated from weaker to stronger models (see Figure 5b).
```

```figure
id: distillation-scaling-law
title: Distilled student cross-entropy *L*_S against teacher cross-entropy *L*_T
about: Equation 8 of Busbridge, Shidani, Weers, Ramapuram, Littwin and Webb, Distillation Scaling Laws (ICML 2025), L_S = L_T + L_T^(−c0) (1 + (L_T/(L̃_S d1))^(1/f1))^(−c1 f1) (A/N_S^α′ + c2/D_S^β′)^γ′, with L̃_S given by the supervised scaling law of their Equation 1 and the coefficients fitted in their Table 6. Drawn for teacher cross-entropy L_T from 1.3 to 4.0, with student size and distillation tokens set by the controls; the grey lines are the teacher cross-entropy L_T and the supervised student cross-entropy L̃_S, and the vertical rule is the transition L_T = d1 L̃_S of Section 4.3.
x: teacher cross-entropy *L*_T | 1.3 .. 4.0
y: cross-entropy | 1.8 .. 4.2
control: lns | student parameters, log₁₀ *N*_S | 8, 9, 10 | 9
control: lds | distillation tokens, log₁₀ *D*_S | 9, 10, 11 | 10
let: tilde = 1.220 + (3355/(10^lns)^0.408 + 18186/(10^lds)^0.431)^0.452
let: mimic = 2243/(10^lns)^0.321 + 24181/(10^lds)^0.637
series: distilled student *L*_S | x + x^(-2.549) * (1 + (x/(tilde * 1.315))^(1/0.090))^(-522.6 * 0.090) * mimic^0.764
series: teacher *L*_T | x | grey
series: supervised student *L̃*_S | tilde | grey
rule: x = 1.315 * tilde | transition *L*_T = *d*₁ *L̃*_S
```

> [!notation]
> - $L_{\mathrm{S}}$ — the validation cross-entropy of the distilled student under the data, as a function of the student's size, the tokens it is distilled on and the teacher's cross-entropy.
> - $L_{\mathrm{T}}$ — the cross-entropy of the teacher under the data, itself estimated from the teacher's size and training tokens by the supervised scaling law.
> - $\widetilde{L}_{\mathrm{S}}$ — the cross-entropy the student would reach if trained on the same tokens in the supervised way, from the supervised scaling law.
> - $N_{\mathrm{T}}$, $N_{\mathrm{S}}$ — the numbers of non-embedding parameters of the teacher and of the student.
> - $D_{\mathrm{T}}$, $D_{\mathrm{S}}$ — the numbers of tokens the teacher is pretrained on and the student is distilled on.
> - $A$, $c_2$, $\alpha'$, $\beta'$, $\gamma'$ — the fitted coefficients of the student part of the law: $A$ and $c_2$ scale the contributions of the student's size and of its distillation tokens, $\alpha'$ and $\beta'$ their exponents, and $\gamma'$ the outer exponent. The source writes the second one with a letter the wiki's registry gives to the batch size, so this note renames it $c_2$.
> - $c_0$, $c_1$, $d_1$, $f_1$ — the fitted coefficients of the teacher part: $c_0$ scales the whole term by $L_{\mathrm{T}}^{-c_0}$, $d_1$ is the ratio at which the paper places the transition between the two power-law regions — where the teacher's and the supervised student's cross-entropies are in the ratio $d_1$ — and $c_1$ and $f_1$ set the two sides of the transition.

## Method

All models are [[Transformers|transformers]] of the paper's Appendix I design (multi-headed attention, pre-normalization with RMSNorm, rotary position embeddings, sequence length 4096), trained with the simple maximal-update parameterization, decoupled weight decay and the English-only subset of the C4 corpus. The objective is pure distillation: the cross-entropy against the teacher's next-token distribution at temperature one, with no weight on the hard-label term, a choice the paper verifies against the optimal weight (its Section G.1) and against temperature one (Section G.2); a $10^{-4}$ Z-loss is used for stability (its Appendix I). The teacher is trained on a different split of the data from the student's. The data for the fit comes from three protocols: six Chinchilla-optimal teachers (tokens-per-parameter ratio about 20) from 198 million to 7.75 billion parameters, with students varied along isoflop profiles; students at a fixed ratio, with teachers varied along isoflop profiles; and teachers and students both at the fixed ratio, at several student ratios. In the fixed-teacher/student-IsoFLOP protocol, the student compute budgets are $3 \times 10^{19}$, $10^{20}$, $3 \times 10^{20}$ and $10^{21}$ floating-point operations, with a few additional runs at $3 \times 10^{21}$. The coefficients are fitted in the paper's Appendix F.

## Remarks

- The paper stresses that its "cross-entropy" is always with respect to the data, not with respect to the teacher: the student's cross-entropy measures how well the student predicts the text, not how well it matches the teacher.
- The law has three properties built into its form: an infinitely capable student reaches the teacher's cross-entropy, a random teacher produces random students, and the capacity-gap behavior follows from a transition at the ratio of the teacher's cross-entropy to the supervised student's, which the paper reads as a measure of the relative learning abilities of the teacher and the student on a reference task.
- The coefficients are specific to this architecture, dataset and setup, and the functional form is not derived from first principles; the paper lists this among its limitations.
- The source writes the student's size as `N_S`, the teacher's cross-entropy as `L_T`, the supervised student's cross-entropy as `L̃_S` and the distillation temperature as `τ`; this note writes the three first with upright subscripts and keeps `τ` out, since the runs use temperature one.
